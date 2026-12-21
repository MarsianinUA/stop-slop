use kit::oxc::ast::ast::Expression;
use kit::prelude::*;

#[derive(Deserialize)]
#[serde(crate = "kit::serde", deny_unknown_fields)]
pub struct Check {}

impl Rule for Check {
    fn on_file<'a>(&self, cx: &mut Cx<'_, 'a>) {
        let file = cx.file();
        let names: Vec<String> = class_file_classes(file)
            .iter()
            .map(|class| format!("`{}`", class.name))
            .collect();
        let classes = match names.as_slice() {
            [] => return,
            [name] => format!("class {name}"),
            _ => format!("classes {}", names.join(", ")),
        };
        let mut constants = top_bindings(file);
        constants.retain(|binding| binding.kind == TopKind::Constant);
        if constants.is_empty() {
            return;
        }
        let decorator_values = if kit::suffix_of(file.path) == Some("module") {
            // A module file holds only its metadata: a provider goes to a `*.provider.ts`.
            Vec::new()
        } else {
            read_by_decorators(file, &constants)
        };
        for binding in &constants {
            let has_home = binding
                .init
                .is_some_and(|init| is_literal_value(init) || is_symbol(file, init));
            if has_home || !decorator_values.contains(&binding.span) {
                cx.report(binding.span)
                    .arg("name", binding.span.source_text(file.text))
                    .arg("classes", &classes);
            }
        }
    }
}

/// An injection token, which others import: `Symbol('ORDERS')`, `Symbol.for('orders')`.
fn is_symbol(file: &File<'_>, value: &Expression<'_>) -> bool {
    call_of(value).is_some_and(|call| {
        is_global(file, &call.callee, "Symbol")
            || global_member(file, &call.callee) == Some(("Symbol", "for"))
    })
}

/// The constants a decorator reads (`@Tool(SPEC)`), itself or through another of them (`SPEC`
/// holds `schema`). A decorator's arguments run before the class exists, so they cannot be its
/// fields.
fn read_by_decorators(file: &File<'_>, constants: &[TopBinding<'_>]) -> Vec<Span> {
    let nodes = file.semantic.nodes();
    let scoping = file.semantic.scoping();
    let mut readers: Vec<Span> = nodes
        .iter()
        .filter(|node| matches!(node.kind(), AstKind::Decorator(_)))
        .map(|node| node.span())
        .collect();
    let mut read = Vec::new();
    while let Some(reader) = readers.pop() {
        for constant in constants {
            let is_read = constant.symbols.iter().any(|&symbol| {
                scoping.get_resolved_references(symbol).any(|reference| {
                    reader.contains_inclusive(nodes.get_node(reference.node_id()).span())
                })
            });
            if is_read && !read.contains(&constant.span) {
                read.push(constant.span);
                readers.extend(constant.init.map(GetSpan::span));
            }
        }
    }
    read
}
