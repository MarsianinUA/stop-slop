use std::collections::{BTreeMap, HashSet};

use kit::oxc::ast::ast::{
    TSLiteral, TSSignature, TSType, TSTypeName, TSTypeOperatorOperator, TSTypeParameter,
};
use kit::prelude::*;

/// Utilities whose union argument lists keys of another type.
const KEY_UTILITIES: &[&str] = &["Pick", "Omit"];

#[derive(Deserialize)]
#[serde(crate = "kit::serde", deny_unknown_fields)]
pub struct Check {}

impl Rule for Check {
    fn on_file<'a>(&self, cx: &mut Cx<'_, 'a>) {
        let file = cx.file();
        let nodes = file.semantic.nodes();
        // A type that is a member of two unions is reported once.
        let mut reported = HashSet::new();
        for node in nodes.iter() {
            let AstKind::TSUnionType(union) = node.kind() else {
                continue;
            };
            if is_selector(file, node) {
                continue;
            }
            if !is_string_union(&union.types) {
                for span in discriminants(file, &union.types) {
                    if reported.insert(span) {
                        cx.report(span)
                            .arg("name", one_line(span.source_text(file.text)));
                    }
                }
                continue;
            }
            let parent = nodes.parent_kind(node.id());
            // A piece of a text to match: `${'u' | ''}int${number}`.
            if matches!(parent, AstKind::TSTemplateLiteralType(_)) || is_key_list(file, node) {
                continue;
            }
            if let AstKind::TSTypeAliasDeclaration(alias) = parent {
                cx.report(Span::new(alias.span.start, union.span.end))
                    .arg("name", alias.id.name);
            } else {
                cx.report(union.span)
                    .arg("name", one_line(union.span.source_text(file.text)));
            }
        }
    }
}

/// Two or more string literals, and nothing else but `null` and `undefined`:
/// `'peek' | 'charge' | null`.
fn is_string_union(types: &[TSType<'_>]) -> bool {
    types.iter().filter_map(string_literal).count() >= 2
        && types.iter().all(|ty| {
            string_literal(ty).is_some()
                || matches!(ty, TSType::TSNullKeyword(_) | TSType::TSUndefinedKeyword(_))
        })
}

fn string_literal<'a>(ty: &TSType<'a>) -> Option<&'a str> {
    let TSType::TSLiteralType(literal) = ty else {
        return None;
    };
    match &literal.literal {
        TSLiteral::StringLiteral(text) => Some(text.value.as_str()),
        _ => None,
    }
}

/// Inside the second argument of `Extract` or `Exclude`: the words are those of the type it picks
/// from, and a member of an own enum matches none of them.
fn is_selector(file: &File<'_>, union: &AstNode<'_>) -> bool {
    file.semantic
        .nodes()
        .ancestor_kinds(union.id())
        .any(|kind| {
            let AstKind::TSTypeReference(reference) = kind else {
                return false;
            };
            let TSTypeName::IdentifierReference(id) = &reference.type_name else {
                return false;
            };
            matches!(id.name.as_str(), "Extract" | "Exclude")
                && file.semantic.is_reference_to_global_variable(id)
                && reference
                    .type_arguments
                    .as_ref()
                    .and_then(|arguments| arguments.params.get(1))
                    .is_some_and(|selector| selector.span().contains_inclusive(union.span()))
        })
}

/// The union lists keys of another type, so it is no set of values: `Row['id' | 'name']`, the keys
/// of a mapped type, `Pick<Row, 'id' | 'name'>`, `<K extends 'id' | 'name'>(key: K): Row[K]`.
fn is_key_list(file: &File<'_>, union: &AstNode<'_>) -> bool {
    let nodes = file.semantic.nodes();
    let span = union.span();
    let parent = nodes.parent_node(union.id());
    match parent.kind() {
        AstKind::TSIndexedAccessType(access) => access.index_type.span() == span,
        AstKind::TSMappedType(mapped) => mapped.constraint.span() == span,
        AstKind::TSTypeParameter(parameter) => {
            parameter
                .constraint
                .as_ref()
                .is_some_and(|constraint| constraint.span() == span)
                && is_index(file, parameter)
        }
        AstKind::TSTypeParameterInstantiation(arguments) => {
            let generic = match nodes.parent_kind(parent.id()) {
                AstKind::TSTypeReference(reference) => &reference.type_name,
                AstKind::TSInterfaceHeritage(heritage) => &heritage.type_name,
                AstKind::TSClassImplements(implements) => &implements.expression,
                _ => return false,
            };
            let index = arguments.params.iter().position(|ty| ty.span() == span);
            index.is_some_and(|index| takes_keys(file, generic, index))
        }
        _ => false,
    }
}

/// Some place reads a field by the type parameter: `Row[K]`.
fn is_index(file: &File<'_>, parameter: &TSTypeParameter<'_>) -> bool {
    let nodes = file.semantic.nodes();
    let mut uses = file
        .semantic
        .scoping()
        .get_resolved_references(parameter.name.symbol_id());
    uses.any(|usage| {
        let reference = nodes.parent_node(usage.node_id());
        matches!(nodes.parent_kind(reference.id()), AstKind::TSIndexedAccessType(access)
            if access.index_type.span() == reference.span())
    })
}

/// The type argument at `index` of the generic lists keys: `Pick` and `Omit`, or a generic of this
/// file whose parameter there `extends keyof` something. What an imported generic asks for is not
/// seen, so there every argument after the first counts: `SetRequired<Row, 'id' | 'name'>`.
fn takes_keys(file: &File<'_>, generic: &TSTypeName<'_>, index: usize) -> bool {
    let TSTypeName::IdentifierReference(id) = generic else {
        return false;
    };
    let scoping = file.semantic.scoping();
    let Some(symbol) = scoping.get_reference(id.reference_id()).symbol_id() else {
        return KEY_UTILITIES.contains(&id.name.as_str());
    };
    if scoping.symbol_flags(symbol).is_import() {
        return index > 0;
    }
    let nodes = file.semantic.nodes();
    let parameters = match nodes.kind(scoping.symbol_declaration(symbol)) {
        AstKind::TSTypeAliasDeclaration(alias) => &alias.type_parameters,
        AstKind::TSInterfaceDeclaration(interface) => &interface.type_parameters,
        AstKind::Class(class) => &class.type_parameters,
        _ => return false,
    };
    parameters
        .as_ref()
        .and_then(|list| list.params.get(index)?.constraint.as_ref())
        .is_some_and(|constraint| {
            matches!(constraint, TSType::TSTypeOperatorType(operator)
                if operator.operator == TSTypeOperatorOperator::Keyof)
        })
}

/// The fields whose string literal tells the members of a union apart (`kind: 'card'`): the same
/// key in two or more members, each written in the union or declared in this file. A key with one
/// literal everywhere tells nothing apart: `jsonrpc: '2.0'`.
fn discriminants<'a>(file: &File<'a>, types: &'a [TSType<'a>]) -> Vec<Span> {
    let mut by_key: BTreeMap<_, Vec<(&str, Span)>> = BTreeMap::new();
    let members = types
        .iter()
        .filter_map(|ty| type_members(file, unwrapped_type(file, ty)))
        .flatten();
    for member in members {
        let TSSignature::TSPropertySignature(property) = member else {
            continue;
        };
        let (Some(key), Some(annotation)) = (property.key.static_name(), &property.type_annotation)
        else {
            continue;
        };
        let ty = &annotation.type_annotation;
        if let Some(value) = string_literal(ty) {
            let span = Span::new(property.key.span().start, ty.span().end);
            by_key.entry(key).or_default().push((value, span));
        }
    }
    by_key
        .into_values()
        .filter(|fields| fields.iter().any(|(value, _)| *value != fields[0].0))
        .flatten()
        .map(|(_, span)| span)
        .collect()
}
