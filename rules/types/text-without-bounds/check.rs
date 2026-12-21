use kit::oxc::ast::ast::{CallExpression, Decorator, Expression};
use kit::prelude::*;

/// Words of a file name whose text no outside caller writes: a row of the project's own table,
/// the settings of a deployment.
const TRUSTED_FILES: [&str; 4] = ["row", "rows", "config", "env"];

/// Calls on `z.string()` that let a null character through, a length limit too. Any other one
/// (`.regex`, `.refine`, `.transform`, `.pipe`) may refuse it.
const OPEN_CALLS: &[&str] = &[
    "min",
    "max",
    "length",
    "nonempty",
    "trim",
    "toLowerCase",
    "toUpperCase",
    "normalize",
    "optional",
    "nullable",
    "nullish",
    "default",
    "prefault",
    "catch",
    "describe",
    "meta",
    "brand",
    "readonly",
];

/// The same for the decorators of `class-validator`.
const OPEN_DECORATORS: &[&str] = &[
    "IsString",
    "IsNotEmpty",
    "IsDefined",
    "IsOptional",
    "ValidateIf",
    "MinLength",
    "MaxLength",
    "Length",
    "Allow",
];

#[derive(Deserialize)]
#[serde(crate = "kit::serde", deny_unknown_fields)]
pub struct Check {
    /// The last word of a field that holds free text: `name` also stands for `displayName`.
    fields: Vec<String>,
}

impl Rule for Check {
    const NODES: &'static [AstType] = &[AstType::ObjectProperty, AstType::PropertyDefinition];

    fn on_node<'a>(&self, node: &AstNode<'a>, cx: &mut Cx<'_, 'a>) {
        let file = cx.file();
        let (key, is_open) = match node.kind() {
            AstKind::ObjectProperty(property) => (
                &property.key,
                call_of(&property.value).is_some_and(is_open_schema) && !is_in_loose(file, node),
            ),
            AstKind::PropertyDefinition(property) => {
                (&property.key, is_open_field(file, &property.decorators))
            }
            _ => return,
        };
        if !is_open {
            return;
        }
        let Some(name) = key.static_name() else {
            return;
        };
        let is_text = words(&name)
            .last()
            .is_some_and(|word| self.fields.iter().any(|f| f.eq_ignore_ascii_case(word)));
        if is_text && !file_name_has_word(file, &TRUSTED_FILES.map(String::from)) {
            cx.report(key.span()).arg("name", name);
        }
    }
}

/// `z.string()`, alone or under `OPEN_CALLS` only: `z.string().trim().min(1)`.
fn is_open_schema(call: &CallExpression<'_>) -> bool {
    let Some(member) = call.callee.get_member_expr() else {
        return false;
    };
    let Some(method) = member.static_property_name() else {
        return false;
    };
    match member.object() {
        Expression::Identifier(id) => id.name == "z" && method == "string",
        Expression::CallExpression(inner) => OPEN_CALLS.contains(&method) && is_open_schema(inner),
        _ => false,
    }
}

/// Inside `z.looseObject({ .. })`: it reads the answer of a provider, not an input.
fn is_in_loose(file: &File<'_>, property: &AstNode<'_>) -> bool {
    file.semantic
        .nodes()
        .ancestor_kinds(property.id())
        .any(|kind| {
            matches!(kind, AstKind::CallExpression(call)
            if call.callee.get_member_expr().and_then(|member| member.static_property_name()) == Some("looseObject"))
        })
}

/// A field with `@IsString()` of `class-validator` and no decorator that may refuse a null character. One
/// of the project's own may; those of Swagger and `class-transformer` refuse nothing.
fn is_open_field(file: &File<'_>, decorators: &[Decorator<'_>]) -> bool {
    let names: Vec<Option<(&str, &str)>> = decorators
        .iter()
        .map(|decorator| match &call_of(&decorator.expression)?.callee {
            Expression::Identifier(id) => {
                imported_name(file, id).map(|(module, name)| (package_name(module), name))
            }
            _ => None,
        })
        .collect();
    names.contains(&Some(("class-validator", "IsString")))
        && names.iter().all(|name| match name {
            Some(("class-validator", name)) => OPEN_DECORATORS.contains(name),
            Some((package, _)) => matches!(*package, "@nestjs/swagger" | "class-transformer"),
            None => false,
        })
}
