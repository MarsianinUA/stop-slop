use std::collections::BTreeMap;
use std::panic::resume_unwind;
use std::thread;

use camino::{Utf8Path, Utf8PathBuf};
use engine::{Changed, Cut, Engine, Finding, FixCount, LineRange, Mode, RuleState, SourceFile};
use kit::{EnumIndex, Fact, Facts, Package};
use project::ProjectFacts;
use repo::{Repo, Snapshot, WorkTree};
use scope::{Base, BaseReason, GhPrBase, PullRequest, Scope, ScopeRequest, ScopedFile, Skipped};
use state::State;

use crate::args::CheckArgs;
use crate::error::{CliError, Exit};
use crate::output::{self, JsonLayout};

/// `files` holds only the files that were read.
pub(crate) struct Checked {
    pub(crate) pr: Option<PullRequest>,
    pub(crate) base: Option<Base>,
    pub(crate) files: Vec<Utf8PathBuf>,
    /// The changed lines of each file of `files`; empty without a base.
    pub(crate) changed: BTreeMap<Utf8PathBuf, Vec<LineRange>>,
    pub(crate) skipped: Vec<Skipped>,
    pub(crate) findings: Vec<Finding>,
    pub(crate) fixed: Vec<FixCount>,
    /// Every rule of the set; active when its group condition holds for one of `files`.
    pub(crate) rules: Vec<RuleState>,
}

pub(crate) fn run(args: CheckArgs) -> Result<Exit, CliError> {
    let json = args.json;
    let layout = JsonLayout::new(args.pretty);
    let checked = check(args)?;
    let text = if json {
        output::check_json(&checked, layout)
    } else {
        output::check_text(&checked)
    };
    output::print(&text)?;
    Ok(if checked.findings.is_empty() {
        Exit::Clean
    } else {
        Exit::Found
    })
}

fn check(args: CheckArgs) -> Result<Checked, CliError> {
    let repo = crate::cwd_repo()?;
    let state = State::open(repo.git_common_dir());
    // Before `scope`: a broken `config.toml` fails before the git calls of the diff.
    let engine = crate::engine_for(&rules::RULESET, &state)?;
    scan(&repo, &engine, args)
}

pub(crate) fn scan(repo: &Repo, engine: &Engine, mut args: CheckArgs) -> Result<Checked, CliError> {
    let pr = args
        .pr
        .map(|number| pull_request(repo, number))
        .transpose()?;
    if let Some(pr) = &pr {
        // The head oid rather than `refs/stop-slop/pr-<n>`: the commit `fetch_pr` checked,
        // whatever moves the ref later.
        args.rev = Some(pr.head.clone());
        args.base = Some(format!("origin/{}", pr.base));
    }
    let snapshot = match &args.rev {
        Some(rev) => repo.at_rev(rev)?,
        None => repo.worktree(),
    };
    let fix = args.fix;
    // Built once for `Fix` and `Check`: `Fix` does not edit `package.json`, `tsconfig.json`
    // or the values of enums, and `Check` runs every rule `Fix` runs.
    let mut needed = engine.facts_needed(Mode::Check);
    let enums_needed = needed.contains(&Fact::Enums);
    needed.retain(|fact| *fact != Fact::Enums);

    // The enum index greps the whole repo and does not depend on the files, so it runs
    // beside `scope` and is joined last: on a diff of 30 files 95 ms instead of 150 in turn.
    let (prepared, index) = thread::scope(|threads| {
        let index = enums_needed
            .then(|| threads.spawn(|| ProjectFacts::load(&snapshot, &[], &[Fact::Enums])));
        let prepared = prepare(repo, &snapshot, request(args), &needed);
        let index = index.map(|index| index.join().unwrap_or_else(|panic| resume_unwind(panic)));
        (prepared, index)
    });
    // A `scope` error names the base or the path the user gave, so it goes first.
    let (mut scope, facts, mut sources) = prepared?;
    let index = index.transpose()?;
    // `--pr` gave the base as a flag, but it is the base of the pull request.
    if pr.is_some()
        && let Some(base) = &mut scope.base
    {
        base.reason = BaseReason::Pr;
    }
    let joined = Joined {
        files: &facts,
        // Without `Fact::Enums` no thread ran, and the empty index of `facts` stands in.
        enums: index.as_ref().unwrap_or(&facts),
    };

    let mut fixed = Vec::new();
    if let Snapshot::WorkTree(tree) = &snapshot
        && fix
    {
        fixed = write_fixes(engine, tree, &mut sources, &joined)?;
        if !fixed.is_empty()
            && let Some(base) = &scope.base
        {
            scope.skipped = rescope(repo, &snapshot, base, &mut sources)?;
        }
    }
    let files: Vec<Utf8PathBuf> = sources.iter().map(|source| source.path.clone()).collect();
    let rules = engine.rule_states(&joined, &files);
    let changed = sources
        .iter()
        .filter_map(|source| Some((source.path.clone(), source.changed.as_ref()?.lines.clone())))
        .collect();
    let report = engine.run(sources, &joined, Mode::Check);
    Ok(Checked {
        pr,
        base: scope.base,
        files,
        changed,
        skipped: scope.skipped,
        findings: report.findings,
        fixed,
        rules,
    })
}

fn pull_request(repo: &Repo, number: u32) -> Result<PullRequest, CliError> {
    let pr = scope::pull_request(repo.root(), number)?;
    repo.fetch_pr(number, &pr.base, &pr.head)?;
    Ok(pr)
}

/// Writes only the files `Fix` changed. Their `sources` get the written bytes, so `Check`
/// reads nothing again.
fn write_fixes(
    engine: &Engine,
    tree: &WorkTree,
    sources: &mut [SourceFile],
    facts: &dyn Facts,
) -> Result<Vec<FixCount>, CliError> {
    let copies = sources
        .iter()
        .map(|source| SourceFile {
            path: source.path.clone(),
            bytes: source.bytes.clone(),
            changed: None,
        })
        .collect();
    let report = engine.run(copies, facts, Mode::Fix);
    let mut rewritten: BTreeMap<_, _> = report
        .rewritten
        .into_iter()
        .map(|file| (file.path, file.bytes))
        .collect();
    for source in sources {
        if let Some(bytes) = rewritten.remove(&source.path) {
            tree.write(&source.path, &bytes)?;
            source.bytes = bytes;
        }
    }
    Ok(report.fixed)
}

/// Takes the changed lines of `sources` and the skipped files anew after `Fix` wrote them.
fn rescope(
    repo: &Repo,
    snapshot: &Snapshot,
    base: &Base,
    sources: &mut Vec<SourceFile>,
) -> Result<Vec<Skipped>, CliError> {
    // The oid of the first base, not a new search: no second `gh` call (half a second of
    // network) and no second ancestor search.
    let request = ScopeRequest::Branch {
        base: Some(base.oid.to_string()),
    };
    let again = scope::resolve(repo, snapshot, &GhPrBase, request)?;
    let mut by_path: BTreeMap<_, _> = again
        .files
        .into_iter()
        .map(|file| (file.path, file.changed))
        .collect();
    // A file that became as in the base drops out; `Fix` creates no files, so none comes in.
    sources.retain_mut(|source| match by_path.remove(&source.path) {
        Some(changed) => {
            source.changed = changed.map(engine_changed);
            true
        }
        None => false,
    });
    Ok(again.skipped)
}

fn request(args: CheckArgs) -> ScopeRequest {
    if !args.files.is_empty() {
        ScopeRequest::Files(args.files)
    } else if args.all {
        ScopeRequest::All
    } else {
        ScopeRequest::Branch { base: args.base }
    }
}

/// The files move out of the scope into the `SourceFile`s.
pub(crate) fn prepare(
    repo: &Repo,
    snapshot: &Snapshot,
    request: ScopeRequest,
    needed: &[Fact],
) -> Result<(Scope, ProjectFacts, Vec<SourceFile>), CliError> {
    let mut scope = scope::resolve(repo, snapshot, &GhPrBase, request)?;
    let files = std::mem::take(&mut scope.files);
    let paths: Vec<Utf8PathBuf> = files.iter().map(|file| file.path.clone()).collect();
    let facts = ProjectFacts::load(snapshot, &paths, needed)?;
    let bytes = snapshot.read(&paths)?;
    Ok((scope, facts, sources(files, bytes)))
}

/// `None` is a file of the index removed from the disk (`--all`): it is not checked.
fn sources(files: Vec<ScopedFile>, bytes: Vec<Option<Vec<u8>>>) -> Vec<SourceFile> {
    files
        .into_iter()
        .zip(bytes)
        .filter_map(|(file, bytes)| {
            Some(SourceFile {
                path: file.path,
                bytes: bytes?,
                changed: file.changed.map(engine_changed),
            })
        })
        .collect()
}

fn engine_changed(changed: scope::Changed) -> Changed {
    Changed {
        lines: changed
            .lines
            .into_iter()
            .map(|line| LineRange {
                start: line.start,
                end: line.end,
            })
            .collect(),
        cuts: changed
            .cuts
            .into_iter()
            .map(|cut| Cut {
                start: cut.start,
                count: cut.count,
            })
            .collect(),
        new_path: changed.new_path,
    }
}

struct Joined<'f> {
    files: &'f ProjectFacts,
    enums: &'f ProjectFacts,
}

impl Facts for Joined<'_> {
    fn package(&self, file: &Utf8Path) -> Option<&Package> {
        self.files.package(file)
    }

    fn aliases(&self, file: &Utf8Path) -> &[String] {
        self.files.aliases(file)
    }

    fn checks_returns(&self, file: &Utf8Path) -> bool {
        self.files.checks_returns(file)
    }

    fn enums(&self) -> &EnumIndex {
        self.enums.enums()
    }
}
