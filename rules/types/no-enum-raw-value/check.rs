use kit::EnumMember;
use kit::oxc::ast::ast::{BinaryOperator, CallExpression, Expression, UnaryOperator};
use kit::prelude::*;

#[derive(Deserialize)]
#[serde(crate = "kit::serde", deny_unknown_fields)]
pub struct Check {}

impl Rule for Check {
    const USES: &'static [Fact] = &[Fact::Enums];
    const NODES: &'static [AstType] = &[AstType::StringLiteral, AstType::TemplateLiteral];

    fn on_node<'a>(&self, node: &AstNode<'a>, cx: &mut Cx<'_, 'a>) {
        let file = cx.file();
        let span = node.span();
        if !is_value(file.semantic.nodes().parent_kind(node.id()), span)
            || is_other_word(file, node)
        {
            return;
        }
        let value = match node.kind() {
            AstKind::StringLiteral(literal) => literal.value.as_str(),
            AstKind::TemplateLiteral(template) => match template.single_quasi() {
                Some(value) => value.as_str(),
                None => return,
            },
            _ => return,
        };
        let mut members: Vec<String> = Vec::new();
        for member in cx.facts().enums().by_value(value) {
            if !knows_enum(file, member) || is_row_title(file, node, member) {
                continue;
            }
            let text = format!("`{}.{}`", member.enum_name, member.member);
            if !members.contains(&text) {
                members.push(text);
            }
        }
        if members.is_empty() {
            return;
        }
        cx.report(span)
            .arg("raw", span.source_text(file.text))
            .arg("member", members.join(" or "));
    }
}

/// A string from another vocabulary that only spells a member's value: what `typeof` gives, the
/// name of a Nest config (`registerAs('prices', ..)`, `config.get('prices')`).
fn is_other_word(file: &File<'_>, literal: &AstNode<'_>) -> bool {
    let nodes = file.semantic.nodes();
    let parent = nodes.parent_node(literal.id());
    match parent.kind() {
        AstKind::BinaryExpression(binary) => is_typeof(&binary.left) || is_typeof(&binary.right),
        AstKind::SwitchCase(_) => matches!(nodes.parent_kind(parent.id()),
            AstKind::SwitchStatement(switch) if is_typeof(&switch.discriminant)),
        AstKind::CallExpression(call) => {
            let is_first = call
                .arguments
                .first()
                .is_some_and(|first| first.span() == literal.span());
            is_first && names_config(file, call)
        }
        _ => false,
    }
}

fn is_typeof(expression: &Expression<'_>) -> bool {
    matches!(expression.get_inner_expression(), Expression::UnaryExpression(unary)
        if unary.operator == UnaryOperator::Typeof)
}

/// `registerAs(..)`, or `get` / `getOrThrow` of `config` or `configService`, a field too:
/// `this.configService`, `this.#config`.
fn names_config(file: &File<'_>, call: &CallExpression<'_>) -> bool {
    if matches!(&call.callee, Expression::Identifier(callee) if callee.name == "registerAs") {
        return true;
    }
    let Some(member) = call.callee.get_member_expr() else {
        return false;
    };
    let object = member.object().get_inner_expression().span();
    let name = object.source_text(file.text).rsplit(['.', '#']).next();
    matches!(member.static_property_name(), Some("get" | "getOrThrow"))
        && matches!(name, Some("config" | "configService"))
}

/// The first cell of a row of `it.each` that also holds the member it spells
/// (`['failed', Status.Failed]`): the title of the case. Without the member, or next to another one
/// (`['failed', Status.Done]`), it may be the input.
fn is_row_title(file: &File<'_>, literal: &AstNode<'_>, spelled: &EnumMember) -> bool {
    let nodes = file.semantic.nodes();
    let row_node = nodes.parent_node(literal.id());
    let table = nodes.parent_node(row_node.id());
    let (AstKind::ArrayExpression(row), AstKind::ArrayExpression(_)) =
        (row_node.kind(), table.kind())
    else {
        return false;
    };
    // The table may stand under `as const` or `satisfies`.
    let owner = nodes.parent_kind(outer_assertion(file, table).id());
    let holds_member = row.elements.iter().any(|cell| {
        cell.as_expression()
            .and_then(Expression::get_member_expr)
            .is_some_and(|member| {
                matches!(member.object(), Expression::Identifier(id)
                    if id.name == spelled.enum_name.as_str())
                    && member.static_property_name() == Some(spelled.member.as_str())
            })
    });
    row.elements[0].span() == literal.span()
        && holds_member
        && matches!(owner, AstKind::CallExpression(call) if is_test_table(file, call))
}

/// `it.each(..)`, `test.each(..)`, `describe.only.each(..)`.
fn is_test_table(file: &File<'_>, call: &CallExpression<'_>) -> bool {
    let callee = call.callee.span().source_text(file.text);
    let mut names = callee.split('.');
    matches!(names.next(), Some("it" | "test" | "describe")) && names.next_back() == Some("each")
}

/// The enum is declared in this file or imported under its own name. An enum the file does not
/// know makes most matches a mere common word (`'error'`, `'update'`); an import under another
/// name or of a namespace is not followed.
fn knows_enum(file: &File<'_>, member: &EnumMember) -> bool {
    let scoping = file.semantic.scoping();
    let Some(symbol) = scoping.get_root_binding(member.enum_name.as_str().into()) else {
        return false;
    };
    // By the flags, not the first declaration: a merged `namespace Source` may come first.
    if scoping.symbol_flags(symbol).is_enum() {
        // Another file may declare an enum of the same name with other members.
        return member.file == file.path;
    }
    let declaration = scoping.symbol_declaration(symbol);
    match file.semantic.nodes().kind(declaration) {
        AstKind::ImportSpecifier(specifier) => {
            specifier.imported.name().as_str() == specifier.local.name.as_str()
        }
        AstKind::ImportDefaultSpecifier(_) => true,
        _ => false,
    }
}

/// A literal under `parent` that is not a value: a type (`source: 'DASHBOARD'` in an
/// interface), an enum member's own value, a module or export name, a key (`obj['x']` and
/// `'x' in obj` too), or the text of a tagged template, which the tag reads its own way
/// (`sql`status``).
fn is_value(parent: AstKind<'_>, span: Span) -> bool {
    let key = match parent {
        AstKind::TSLiteralType(_)
        | AstKind::TSEnumMember(_)
        | AstKind::ImportDeclaration(_)
        | AstKind::ExportFromDeclaration(_)
        | AstKind::ExportAllDeclaration(_)
        | AstKind::ImportExpression(_)
        | AstKind::TSImportType(_)
        | AstKind::TSExternalModuleReference(_)
        | AstKind::TSExternalModuleDeclaration(_)
        | AstKind::ImportAttribute(_)
        | AstKind::ImportSpecifier(_)
        | AstKind::ExportSpecifier(_)
        | AstKind::Directive(_)
        | AstKind::TaggedTemplateExpression(_) => return false,
        AstKind::ObjectProperty(property) => property.key.span(),
        AstKind::PropertyDefinition(property) => property.key.span(),
        AstKind::MethodDefinition(method) => method.key.span(),
        AstKind::AccessorProperty(property) => property.key.span(),
        AstKind::TSPropertySignature(property) => property.key.span(),
        AstKind::TSMethodSignature(method) => method.key.span(),
        AstKind::BindingProperty(property) => property.key.span(),
        AstKind::AssignmentTargetPropertyProperty(property) => property.name.span(),
        AstKind::ComputedMemberExpression(member) => member.expression.span(),
        AstKind::BinaryExpression(binary) if binary.operator == BinaryOperator::In => {
            binary.left.span()
        }
        _ => return true,
    };
    key != span
}
