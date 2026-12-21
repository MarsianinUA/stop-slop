use kit::oxc::ast::ast::Expression;
use kit::prelude::*;

#[derive(Deserialize)]
#[serde(crate = "kit::serde", deny_unknown_fields)]
pub struct Check {}

impl Rule for Check {
    const NODES: &'static [AstType] = &[AstType::ObjectProperty];

    fn on_node<'a>(&self, node: &AstNode<'a>, cx: &mut Cx<'_, 'a>) {
        let file = cx.file();
        if kit::suffix_of(file.path) != Some("module") {
            return;
        }
        let AstKind::ObjectProperty(property) = node.kind() else {
            return;
        };
        if !property.key.is_specific_static_name("useFactory") {
            return;
        }
        let has_block = match property.value.get_inner_expression() {
            Expression::ArrowFunctionExpression(arrow) => arrow.get_function_body().is_some(),
            Expression::FunctionExpression(_) => true,
            _ => false,
        };
        if has_block && !is_in_reported_binding(file, node) {
            cx.report(property.span);
        }
    }
}

/// The node sits in a top-level `const` or function of a file with a class, which
/// `no-constant-in-class-file` or `no-function-in-class-file` reports.
fn is_in_reported_binding(file: &File<'_>, node: &AstNode<'_>) -> bool {
    if class_file_classes(file).is_empty() {
        return false;
    }
    let nodes = file.semantic.nodes();
    let Some(statement) = nodes
        .ancestor_kinds(node.id())
        .take_while(|kind| !matches!(kind, AstKind::Program(_)))
        .last()
    else {
        return false;
    };
    top_bindings(file).iter().any(|binding| {
        binding.kind != TopKind::Variable && statement.span().contains_inclusive(binding.span)
    })
}
