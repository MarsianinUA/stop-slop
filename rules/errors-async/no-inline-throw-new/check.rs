use kit::oxc::ast::ast::Expression;
use kit::prelude::*;

#[derive(Deserialize)]
#[serde(crate = "kit::serde", deny_unknown_fields)]
pub struct Check {
    /// A folder of error factories: `src/orders/errors/order.errors.ts`.
    dirs: Vec<String>,
}

impl Rule for Check {
    const NODES: &'static [AstType] = &[AstType::ThrowStatement];

    fn on_node<'a>(&self, node: &AstNode<'a>, cx: &mut Cx<'_, 'a>) {
        let file = cx.file();
        let AstKind::ThrowStatement(statement) = node.kind() else {
            return;
        };
        let Expression::NewExpression(new) = statement.argument.get_inner_expression() else {
            return;
        };
        // `no-bare-error` reports the bare ones.
        if bare_error(file, &new.callee).is_some() || is_under(file, &self.dirs) {
            return;
        }
        cx.report(statement.span)
            .arg("class", one_line(new.callee.span().source_text(file.text)));
    }
}
