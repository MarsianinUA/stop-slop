use oxc_ast::AstKind;
use oxc_ast::ast::{
    AccessorProperty, Class, MethodDefinitionKind, PropertyDefinition, PropertyKey, TSAccessibility,
};
use oxc_semantic::AstNode;
use oxc_span::GetSpan;

use crate::{File, is_exported};

/// A function or arrow handed to someone else to call: an argument of a call or `new`, the value
/// of a JSX attribute (`onClick={() => save()}`) or of an object property.
pub fn is_callback(file: &File<'_>, function: &AstNode<'_>) -> bool {
    let nodes = file.semantic.nodes();
    let span = function.span();
    match nodes.parent_kind(function.id()) {
        AstKind::CallExpression(call) => call.arguments.iter().any(|arg| arg.span() == span),
        AstKind::NewExpression(new) => new.arguments.iter().any(|arg| arg.span() == span),
        AstKind::JSXExpressionContainer(_) => matches!(
            nodes.parent_kind(nodes.parent_id(function.id())),
            AstKind::JSXAttribute(_)
        ),
        AstKind::ObjectProperty(property) => property.value.span() == span,
        _ => false,
    }
}

/// Someone else sets the signature: the caller of a callback, the property of a setter, the base
/// class of an `override`, the interface of a class that `implements` one (for its public
/// members), the type of the variable or field that holds the function
/// (`const handler: RequestHandler = (req, res, next) => ..`), the type it `satisfies` or is
/// asserted to, the return type of the function that returns it
/// (`function audit(): RequestHandler { return (req, res, next) => .. }`). The function may sit in
/// a branch of `?:`, an operand of `??` / `||` / `&&` or an array element of that value. A named
/// function counts too when its every use stands in such a place (`orders.sort(byPrice)`).
pub fn is_signature_given(file: &File<'_>, function: &AstNode<'_>) -> bool {
    is_place_typed(file, function) || is_only_handed_over(file, function)
}

/// The place of the value itself, without a look at the uses of a name, so that names that hold
/// each other cannot recurse.
fn is_place_typed(file: &File<'_>, function: &AstNode<'_>) -> bool {
    let nodes = file.semantic.nodes();
    let value = held_value(file, function);
    if is_callback(file, value) {
        return true;
    }
    let parent = nodes.parent_node(value.id());
    match parent.kind() {
        AstKind::VariableDeclarator(declarator) => declarator.type_annotation.is_some(),
        AstKind::TSSatisfiesExpression(_)
        | AstKind::TSAsExpression(_)
        | AstKind::TSTypeAssertion(_) => true,
        // The body of an arrow: `(prefix): RequestHandler => (req, res, next) => ..`.
        AstKind::ArrowFunctionExpression(arrow) => arrow.return_type.is_some(),
        AstKind::ReturnStatement(_) => nodes
            .ancestor_kinds(parent.id())
            .find_map(|kind| match kind {
                AstKind::Function(outer) => Some(outer.return_type.is_some()),
                AstKind::ArrowFunctionExpression(outer) => Some(outer.return_type.is_some()),
                _ => None,
            })
            .unwrap_or(false),
        AstKind::PropertyDefinition(PropertyDefinition {
            type_annotation,
            r#static,
            accessibility,
            key,
            ..
        })
        | AstKind::AccessorProperty(AccessorProperty {
            type_annotation,
            r#static,
            accessibility,
            key,
            ..
        }) => {
            type_annotation.is_some()
                || !r#static && is_public(*accessibility, key) && implements(file, parent)
        }
        AstKind::MethodDefinition(method) => {
            method.kind == MethodDefinitionKind::Set
                || method.r#override
                || method.kind == MethodDefinitionKind::Method
                    && !method.r#static
                    && is_public(method.accessibility, &method.key)
                    && implements(file, parent)
        }
        _ => false,
    }
}

/// A function of this file that is not exported and is never called by its name: every use
/// hands it over as a value (`{ useFactory: makeRunners }`, `app.use(noStore)`), and whoever
/// takes it sets the signature.
fn is_only_handed_over(file: &File<'_>, node: &AstNode<'_>) -> bool {
    let nodes = file.semantic.nodes();
    let name = match (node.kind(), nodes.parent_kind(node.id())) {
        (AstKind::Function(function), _) if function.is_declaration() => function.id.as_ref(),
        (_, AstKind::VariableDeclarator(declarator)) => declarator.id.get_binding_identifier(),
        _ => None,
    };
    let Some(symbol) = name.and_then(|id| id.symbol_id.get()) else {
        return false;
    };
    let mut uses = file
        .semantic
        .scoping()
        .get_resolved_references(symbol)
        .peekable();
    uses.peek().is_some()
        && !is_exported(file, symbol)
        && uses.all(|usage| {
            let value = nodes.get_node(usage.node_id());
            let holder = nodes.parent_node(value.id());
            // `{ createOrder }` keeps the project's own name: only whoever types or takes the whole
            // object sets the signature.
            let given = match holder.kind() {
                AstKind::ObjectProperty(property) if property.shorthand => {
                    nodes.parent_node(holder.id())
                }
                _ => value,
            };
            is_place_typed(file, given)
        })
}

/// The value the function makes up: up through the branches of `?:`, the operands of `??`, `||`,
/// `&&` and the elements of an array literal.
fn held_value<'a>(file: &File<'a>, function: &'a AstNode<'a>) -> &'a AstNode<'a> {
    let nodes = file.semantic.nodes();
    let mut value = function;
    loop {
        let parent = nodes.parent_node(value.id());
        let is_part = match parent.kind() {
            AstKind::ConditionalExpression(conditional) => conditional.test.span() != value.span(),
            AstKind::LogicalExpression(_) | AstKind::ArrayExpression(_) => true,
            _ => false,
        };
        if !is_part {
            return value;
        }
        value = parent;
    }
}

pub fn is_public(accessibility: Option<TSAccessibility>, key: &PropertyKey<'_>) -> bool {
    !key.is_private_identifier()
        && !matches!(
            accessibility,
            Some(TSAccessibility::Private | TSAccessibility::Protected)
        )
}

/// The constructor of a decorated class (`@Injectable()`): DI fills its parameters.
pub fn is_di_constructor(file: &File<'_>, function: &AstNode<'_>) -> bool {
    let nodes = file.semantic.nodes();
    let method = nodes.parent_node(function.id());
    matches!(method.kind(), AstKind::MethodDefinition(definition)
        if definition.kind == MethodDefinitionKind::Constructor)
        && member_class(file, method).is_some_and(|class| !class.decorators.is_empty())
}

fn implements(file: &File<'_>, member: &AstNode<'_>) -> bool {
    member_class(file, member).is_some_and(|class| !class.implements.is_empty())
}

/// member -> `ClassBody` -> `Class`.
pub(crate) fn member_class<'a>(file: &File<'a>, member: &AstNode<'a>) -> Option<&'a Class<'a>> {
    let nodes = file.semantic.nodes();
    match nodes.parent_kind(nodes.parent_id(member.id())) {
        AstKind::Class(class) => Some(class),
        _ => None,
    }
}
