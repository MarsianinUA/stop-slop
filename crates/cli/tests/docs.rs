use std::collections::BTreeSet;

use kit::{RuleKind, RuleMeta};
use rules::RULESET;

const RULES_MD: &str = include_str!("../../../docs/rules.md");
const SPEC_MD: &str = include_str!("../../../docs/spec.md");
const README_MD: &str = include_str!("../../../README.md");

fn kind_name(kind: RuleKind) -> &'static str {
    match kind {
        RuleKind::Error => "error",
        RuleKind::Candidate => "candidate",
        RuleKind::Agent => "agent",
    }
}

fn assert_says(doc: &str, name: &str, phrase: &str) {
    assert!(doc.contains(phrase), "{name} does not say: {phrase}");
}

#[test]
fn rules_md_has_a_row_per_rule_with_its_kind_and_fix() {
    // A cell may hold an escaped `\|`, so the kind and the fix are read from the end of the row.
    let mut rows: Vec<(String, &str, &str)> = RULES_MD
        .lines()
        .filter(|line| line.starts_with("| [`"))
        .map(|line| {
            let first = line.split(" | ").next().unwrap();
            let mut cells = line.trim_end_matches('|').rsplit('|').map(str::trim);
            let fix = cells.next().unwrap();
            (first.to_string(), cells.next().unwrap(), fix)
        })
        .collect();
    let mut expected: Vec<_> = RULESET
        .rules
        .iter()
        .map(|def| {
            let (id, group) = (def.meta.id, def.meta.group);
            let link = format!("| [`{id}`](../rules/{group}/{id}/rule.toml)");
            let fix = if def.meta.fix { "yes" } else { "" };
            (link, kind_name(def.meta.kind), fix)
        })
        .collect();
    rows.sort();
    expected.sort();
    assert_eq!(rows, expected);
}

#[test]
fn the_docs_give_the_counts_of_the_ruleset() {
    let total = RULESET.rules.len();
    let count = |is_counted: &dyn Fn(&RuleMeta) -> bool| {
        let rules = RULESET.rules.iter();
        rules.filter(|def| is_counted(&def.meta)).count()
    };
    let of_kind = |kind: RuleKind| count(&|meta| meta.kind == kind);
    let in_group = |group: &str| count(&|meta| meta.group == group);
    let fixing = count(&|meta| meta.fix);
    let opt_in: usize = RULESET
        .groups
        .iter()
        .filter(|group| group.opt_in)
        .map(|group| in_group(group.name))
        .sum();

    assert_says(
        RULES_MD,
        "docs/rules.md",
        &format!("All {total} rules stop-slop checks."),
    );
    assert_says(
        README_MD,
        "README.md",
        &format!("\n{} rules: ", total - opt_in),
    );
    assert_says(
        README_MD,
        "README.md",
        &format!(
            "\nPlus {opt_in} more that stay off until I turn them on for a repo: {} on Node performance",
            in_group("performance"),
        ),
    );
    assert_says(
        README_MD,
        "README.md",
        &format!(" and {} on branching", in_group("branching")),
    );

    let groups: BTreeSet<&str> = RULESET.rules.iter().map(|def| def.meta.group).collect();
    assert_says(
        SPEC_MD,
        "docs/spec.md",
        &format!(
            "The program has {total} rules in {} groups: {} `error`, {} `candidate` and {} `agent`. \
             {fixing} of them fix code themselves. The {opt_in} rules of `performance` and `branching` stay off",
            groups.len(),
            of_kind(RuleKind::Error),
            of_kind(RuleKind::Candidate),
            of_kind(RuleKind::Agent),
        ),
    );
    for group in groups {
        let row = format!("\n| `{group}` | {} | ", in_group(group));
        assert_says(SPEC_MD, "docs/spec.md", &row);
    }
}
