use kit::oxc::ast::ast::{Expression, IdentifierReference, TSType};
use kit::prelude::*;

#[derive(Deserialize)]
#[serde(crate = "kit::serde", deny_unknown_fields)]
pub struct Check {
    keys: Vec<String>,
}

impl Rule for Check {
    const USES: &'static [Fact] = &[Fact::Aliases];
    const NODES: &'static [AstType] = &[AstType::SwitchStatement];

    fn on_node<'a>(&self, node: &AstNode<'a>, cx: &mut Cx<'_, 'a>) {
        let file = cx.file();
        let AstKind::SwitchStatement(switch) = node.kind() else {
            return;
        };
        // Any `default` is the author's choice: without types the rule cannot tell whether the
        // value is wider than the listed members (`switch (raw) { .. default: return null }`).
        if switch.cases.iter().any(|case| case.is_default_case()) {
            return;
        }
        let tests: Vec<&Expression<'_>> = switch
            .cases
            .iter()
            .filter_map(|case| case.test.as_ref())
            .collect();
        let Some(first) = tests.first() else {
            return;
        };
        if !self.is_over_key(&switch.discriminant, &tests) && !is_over_enum(file, &tests) {
            return;
        }
        if cx.facts().checks_returns(file.path) && is_checked_by_return_type(file, node) {
            return;
        }
        cx.report(Span::new(switch.span.start, first.span().end))
            .arg(
                "subject",
                one_line(switch.discriminant.span().source_text(file.text)),
            );
    }
}

impl Check {
    /// `switch (shape.kind)` (or `shape?.kind`) with a key from `keys` and only string cases.
    fn is_over_key(&self, discriminant: &Expression<'_>, tests: &[&Expression<'_>]) -> bool {
        discriminant
            .get_member_expr()
            .and_then(|member| member.static_property_name())
            .is_some_and(|key| self.keys.iter().any(|k| k == key))
            && tests
                .iter()
                .all(|test| static_text(test.get_inner_expression()).is_some())
    }
}

/// Every case is `E.M` (or `E['M']`) with one `E`: a closed set of members.
fn is_over_enum(file: &File<'_>, tests: &[&Expression<'_>]) -> bool {
    let Some(object) = tests.first().and_then(|test| enum_object(test)) else {
        return false;
    };
    is_closed_set(file, object)
        && tests
            .iter()
            .all(|test| enum_object(test).is_some_and(|other| other.name == object.name))
}

/// `E.M` or `E['M']`: the `E`.
fn enum_object<'a>(test: &'a Expression<'a>) -> Option<&'a IdentifierReference<'a>> {
    let member = test.get_inner_expression().as_member_expression()?;
    member.static_property_name()?;
    match member.object() {
        Expression::Identifier(id) => Some(id),
        _ => None,
    }
}

/// An enum of the file, an import, or a `const` object literal (`const Mode = { .. } as const`).
/// A parameter or a `let` holds any object: `case keys.up` does not name a set.
fn is_closed_set(file: &File<'_>, object: &IdentifierReference<'_>) -> bool {
    let scoping = file.semantic.scoping();
    let Some(symbol) = scoping.get_reference(object.reference_id()).symbol_id() else {
        return false;
    };
    let flags = scoping.symbol_flags(symbol);
    if flags.is_enum() || flags.is_import() {
        return true;
    }
    let nodes = file.semantic.nodes();
    let declaration = scoping.symbol_declaration(symbol);
    matches!(nodes.kind(declaration), AstKind::VariableDeclarator(declarator)
    if declarator.id.is_binding_identifier()
        && declarator.init.as_ref().is_some_and(|init| {
            matches!(init.get_inner_expression(), Expression::ObjectExpression(_))
        }))
        && matches!(nodes.parent_kind(declaration), AstKind::VariableDeclaration(list)
            if list.kind.is_const())
}

/// The switch ends a function whose declared return type has no `undefined`: with a member left
/// out the function can end without a `return`, and `tsc` reports that (TS2366). An alias that
/// hides `undefined` passes, since the rule does not follow it. A generator may end without a value.
fn is_checked_by_return_type(file: &File<'_>, switch: &AstNode<'_>) -> bool {
    let nodes = file.semantic.nodes();
    let parent = nodes.parent_node(switch.id());
    let AstKind::FunctionBody(body) = parent.kind() else {
        return false;
    };
    let (return_type, is_async) = match nodes.parent_kind(parent.id()) {
        AstKind::Function(function) if !function.generator => {
            (&function.return_type, function.r#async)
        }
        AstKind::ArrowFunctionExpression(arrow) => (&arrow.return_type, arrow.r#async),
        _ => return false,
    };
    let is_last = body
        .statements
        .last()
        .is_some_and(|last| last.span() == switch.span());
    is_last
        && return_type.as_ref().is_some_and(|annotation| {
            let ty = &annotation.type_annotation;
            // Without `async` the function has to give the promise itself, also a `Promise<void>`.
            let promised = lib_type(file, ty, "Promise")
                .filter(|_| is_async)
                .and_then(|promise| promise.type_arguments.as_ref()?.params.first());
            !may_end_early(promised.unwrap_or(ty))
        })
}

/// A function of this type may end without a `return`: `undefined`, `void`, `any`, `unknown`, a
/// union with one of them, or `asserts`.
fn may_end_early(ty: &TSType<'_>) -> bool {
    match ty {
        TSType::TSUndefinedKeyword(_)
        | TSType::TSVoidKeyword(_)
        | TSType::TSAnyKeyword(_)
        | TSType::TSUnknownKeyword(_) => true,
        TSType::TSUnionType(union) => union.types.iter().any(may_end_early),
        TSType::TSTypePredicate(predicate) => predicate.asserts,
        _ => false,
    }
}
