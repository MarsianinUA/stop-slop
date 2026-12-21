use kit::oxc::ast::ast::{BinaryOperator, BindingPattern, Expression};
use kit::oxc::semantic::NodeId;
use kit::prelude::*;

#[derive(Deserialize)]
#[serde(crate = "kit::serde", deny_unknown_fields)]
pub struct Check {
    /// A function that only reads the text it is given, by its whole name (`BigInt`, `URL`) or its
    /// first word (`parse` for `parseAmount`). The letter case counts: `urlExists` is no `URL`.
    parsers: Vec<String>,
}

/// Methods that shape a text and do not fail: `JSON.parse(text.trim())`.
const TEXT_METHODS: &[&str] = &[
    "trim",
    "includes",
    "split",
    "slice",
    "substring",
    "replace",
    "replaceAll",
    "toLowerCase",
    "toUpperCase",
    "toString",
];

impl Rule for Check {
    const NODES: &'static [AstType] = &[AstType::CatchClause];

    fn on_node<'a>(&self, node: &AstNode<'a>, cx: &mut Cx<'_, 'a>) {
        let file = cx.file();
        let nodes = file.semantic.nodes();
        let AstKind::CatchClause(clause) = node.kind() else {
            return;
        };
        let AstKind::TryStatement(attempt) = nodes.parent_kind(node.id()) else {
            return;
        };
        let uses: Vec<Use> = match clause.param.as_ref().map(|param| &param.pattern) {
            Some(BindingPattern::BindingIdentifier(id)) => file
                .semantic
                .scoping()
                .get_resolved_references(id.symbol_id())
                .filter_map(|reference| use_of(file, nodes.get_node(reference.node_id())))
                .collect(),
            // `catch ({ message })` has read the error already.
            Some(_) => return,
            None => Vec::new(),
        };
        // The whole error went on: into a result, a new error or a log.
        if uses.contains(&Use::Whole) || self.is_probe(file, attempt.block.node_id.get()) {
            return;
        }
        let does = inside(file, node.id()).find_map(|inner| {
            let does = match inner.kind() {
                AstKind::ReturnStatement(_) if uses.is_empty() => {
                    "returns without the error it caught"
                }
                AstKind::ThrowStatement(throw)
                    if matches!(
                        throw.argument.get_inner_expression(),
                        Expression::NewExpression(_) | Expression::CallExpression(_)
                    ) =>
                {
                    "throws a new error without the one it caught"
                }
                _ => return None,
            };
            is_own(file, inner, node.id()).then_some(does)
        });
        if let Some(does) = does {
            cx.report(clause.span).arg("does", does);
        }
    }
}

impl Check {
    /// The `try` only parses a value at hand: one call of a parser, whose arguments call nothing
    /// but parsers and `TEXT_METHODS`. Its failure means that the text is wrong, so there is no
    /// other cause to keep. An `await` or another call brings failures of its own.
    fn is_probe(&self, file: &File<'_>, block: NodeId) -> bool {
        let mut calls = inside(file, block).filter_map(|node| match node.kind() {
            AstKind::CallExpression(call) => Some((call.span, callee_name(&call.callee))),
            AstKind::NewExpression(new) => Some((new.span, callee_name(&new.callee))),
            _ => None,
        });
        // Pre-order: the outer call comes before the calls in its arguments.
        let Some((outer, Some(name))) = calls.next() else {
            return false;
        };
        self.is_parser(name)
            && calls.all(|(span, name)| {
                outer.contains_inclusive(span)
                    && name.is_some_and(|name| self.is_parser(name) || TEXT_METHODS.contains(&name))
            })
            && !inside(file, block).any(|node| matches!(node.kind(), AstKind::AwaitExpression(_)))
    }

    fn is_parser(&self, name: &str) -> bool {
        let words = words(name);
        self.parsers
            .iter()
            .any(|parser| parser == name || words.first() == Some(&parser.as_str()))
    }
}

/// `parse` for `parse(..)`, `JSON.parse(..)` and `schema?.parse(..)`.
fn callee_name<'a>(callee: &'a Expression<'a>) -> Option<&'a str> {
    match callee.get_inner_expression() {
        Expression::Identifier(id) => Some(id.name.as_str()),
        callee => callee.get_member_expr()?.static_property_name(),
    }
}

#[derive(PartialEq, Eq)]
enum Use {
    /// The error itself: `{ cause: error }`, `logger.warn(message, error)`, `String(error)`.
    Whole,
    /// One of its fields: `error.message`, `error['code']`.
    Field,
}

/// What the reference takes from the caught error. `error instanceof X` and `throw error` only
/// sort the errors: they say nothing about the ones the `catch` hides.
fn use_of(file: &File<'_>, reference: &AstNode<'_>) -> Option<Use> {
    let error = outer_assertion(file, reference);
    match file.semantic.nodes().parent_kind(error.id()) {
        AstKind::BinaryExpression(binary) if binary.operator == BinaryOperator::Instanceof => None,
        AstKind::ThrowStatement(_) => None,
        AstKind::StaticMemberExpression(_) | AstKind::ComputedMemberExpression(_) => {
            Some(Use::Field)
        }
        _ => Some(Use::Whole),
    }
}

/// The nodes under `root`: node ids follow the source in pre-order.
fn inside<'b, 'a>(file: &'b File<'a>, root: NodeId) -> impl Iterator<Item = &'b AstNode<'a>> {
    let nodes = file.semantic.nodes();
    let end = nodes.get_node(root).span().end;
    nodes
        .iter()
        .skip(root.index() + 1)
        .take_while(move |node| node.span().start < end)
}

/// The statement belongs to this `catch`: not to a function inside it or to a nested `catch`.
fn is_own(file: &File<'_>, statement: &AstNode<'_>, clause: NodeId) -> bool {
    file.semantic
        .nodes()
        .ancestors(statement.id())
        .take_while(|ancestor| ancestor.id() != clause)
        .all(|ancestor| {
            !ancestor.kind().is_function_like()
                && !matches!(ancestor.kind(), AstKind::CatchClause(_))
        })
}
