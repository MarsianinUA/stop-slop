use kit::prelude::*;

#[derive(Deserialize)]
#[serde(crate = "kit::serde", deny_unknown_fields)]
pub struct Check {
    /// A folder of error factories, as in `no-inline-throw-new`.
    dirs: Vec<String>,
}

impl Rule for Check {
    const NODES: &'static [AstType] = &[AstType::NewExpression];

    fn on_node<'a>(&self, node: &AstNode<'a>, cx: &mut Cx<'_, 'a>) {
        let file = cx.file();
        let AstKind::NewExpression(new) = node.kind() else {
            return;
        };
        let Some(class) = bare_error(file, &new.callee) else {
            return;
        };
        if !is_under(file, &self.dirs) {
            cx.report(new.span).arg("class", class);
        }
    }
}
