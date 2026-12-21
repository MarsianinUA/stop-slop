use kit::oxc::ast::ast::{BindingPattern, FormalParameters, MethodDefinitionKind};
use kit::prelude::*;

#[derive(Deserialize)]
#[serde(crate = "kit::serde", deny_unknown_fields)]
pub struct Check {
    max: u32,
}

impl Rule for Check {
    const NODES: &'static [AstType] = &[AstType::Function, AstType::ArrowFunctionExpression];

    fn on_node<'a>(&self, node: &AstNode<'a>, cx: &mut Cx<'_, 'a>) {
        let file = cx.file();
        let params = match node.kind() {
            // Without a body it is a signature: an overload, an `abstract` method, a `declare`.
            AstKind::Function(function) if function.body.is_some() => &function.params,
            AstKind::ArrowFunctionExpression(arrow) => &arrow.params,
            _ => return,
        };
        // A decorated parameter is filled by the framework; a destructured object is the options.
        let count = params
            .items
            .iter()
            .filter(|parameter| {
                parameter.decorators.is_empty()
                    && !matches!(parameter.pattern, BindingPattern::ObjectPattern(_))
            })
            .count()
            + usize::from(params.rest.is_some());
        if count <= self.max as usize
            || is_ambient(file, node.id())
            || is_signature_given(file, node)
            || is_injected(file, node, params)
            || is_only_handed_over(file, node)
        {
            return;
        }
        cx.report(params.span)
            .arg("count", count)
            .arg("max", self.max);
    }
}

/// A constructor that DI fills: the class has a decorator (`is_di_constructor`), or a parameter is
/// a property (`private readonly store: Store`) or has a decorator (`@Inject(TOKEN)`).
fn is_injected(file: &File<'_>, function: &AstNode<'_>, params: &FormalParameters<'_>) -> bool {
    is_di_constructor(file, function)
        || matches!(file.semantic.nodes().parent_kind(function.id()),
            AstKind::MethodDefinition(definition) if definition.kind == MethodDefinitionKind::Constructor)
            && params
                .items
                .iter()
                .any(|parameter| parameter.has_modifier() || !parameter.decorators.is_empty())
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
            is_signature_given(file, given)
        })
}
