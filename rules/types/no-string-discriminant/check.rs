use std::collections::{BTreeMap, HashSet};

use kit::oxc::ast::ast::{TSSignature, TSType};
use kit::prelude::*;

#[derive(Deserialize)]
#[serde(crate = "kit::serde", deny_unknown_fields)]
pub struct Check {}

impl Rule for Check {
    fn on_file<'a>(&self, cx: &mut Cx<'_, 'a>) {
        let file = cx.file();
        // A type that is a member of two unions is reported once.
        let mut reported = HashSet::new();
        for node in file.semantic.nodes().iter() {
            let AstKind::TSUnionType(union) = node.kind() else {
                continue;
            };
            if is_union_selector(file, node) {
                continue;
            }
            for span in discriminants(file, &union.types) {
                if reported.insert(span) {
                    cx.report(span)
                        .arg("name", one_line(span.source_text(file.text)));
                }
            }
        }
    }
}

/// The fields whose string literal tells the members of a union apart (`kind: 'card'`): the same
/// key in two or more members, each written in the union or declared in this file. A key with one
/// literal everywhere tells nothing apart: `jsonrpc: '2.0'`.
fn discriminants<'a>(file: &File<'a>, types: &'a [TSType<'a>]) -> Vec<Span> {
    let mut by_key: BTreeMap<_, Vec<(&str, Span)>> = BTreeMap::new();
    let members = types
        .iter()
        .filter_map(|ty| type_members(file, unwrapped_type(file, ty)))
        .flatten();
    for member in members {
        let TSSignature::TSPropertySignature(property) = member else {
            continue;
        };
        let (Some(key), Some(annotation)) = (property.key.static_name(), &property.type_annotation)
        else {
            continue;
        };
        let ty = &annotation.type_annotation;
        if let Some(value) = string_literal_type(ty) {
            let span = Span::new(property.key.span().start, ty.span().end);
            by_key.entry(key).or_default().push((value, span));
        }
    }
    by_key
        .into_values()
        .filter(|fields| fields.iter().any(|(value, _)| *value != fields[0].0))
        .flatten()
        .map(|(_, span)| span)
        .collect()
}
