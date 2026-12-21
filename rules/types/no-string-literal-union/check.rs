use kit::oxc::ast::ast::{TSType, TSTypeName, TSTypeOperatorOperator, TSTypeParameter};
use kit::prelude::*;

/// Utilities whose union argument lists keys of another type.
const KEY_UTILITIES: &[&str] = &["Pick", "Omit"];

#[derive(Deserialize)]
#[serde(crate = "kit::serde", deny_unknown_fields)]
pub struct Check {}

impl Rule for Check {
    const NODES: &'static [AstType] = &[AstType::TSUnionType];

    fn on_node<'a>(&self, node: &AstNode<'a>, cx: &mut Cx<'_, 'a>) {
        let file = cx.file();
        let AstKind::TSUnionType(union) = node.kind() else {
            return;
        };
        let parent = file.semantic.nodes().parent_kind(node.id());
        if !is_string_union(&union.types)
            || is_union_selector(file, node)
            || is_key_list(file, node)
            // A piece of a text to match: `${'u' | ''}int${number}`.
            || matches!(parent, AstKind::TSTemplateLiteralType(_))
        {
            return;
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

/// Two or more string literals, and nothing else but `null` and `undefined`:
/// `'peek' | 'charge' | null`.
fn is_string_union(types: &[TSType<'_>]) -> bool {
    types.iter().filter_map(string_literal_type).count() >= 2
        && types.iter().all(|ty| {
            string_literal_type(ty).is_some()
                || matches!(ty, TSType::TSNullKeyword(_) | TSType::TSUndefinedKeyword(_))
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
