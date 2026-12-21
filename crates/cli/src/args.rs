use std::path::PathBuf;

use clap::builder::NonEmptyStringValueParser;
use clap::{Args, Parser, ValueEnum};
use state::Basis;

#[derive(Debug, Parser)]
#[command(
    name = "stop-slop",
    version,
    about = "Checks the TypeScript files of a branch against personal conventions."
)]
pub(crate) enum Command {
    /// Checks the files of the branch.
    Check(CheckArgs),
    /// Checks the file of an agent hook given as JSON on stdin.
    Hook,
    /// Adds an exception for a finding of the branch.
    Ignore {
        /// The fingerprint of the finding, as `check --json` prints it.
        fingerprint: String,
        /// Why the finding is fine here.
        #[arg(long, value_parser = NonEmptyStringValueParser::new())]
        reason: String,
        /// What the reason rests on; an `error` or a `parse-error` needs one.
        #[arg(long)]
        basis: Option<BasisArg>,
        /// The base branch or commit; searched when not given.
        #[arg(long)]
        base: Option<String>,
    },
    /// Turns the hook on in this repository.
    Enable,
    /// Turns the hook off in this repository; exceptions and config stay.
    Disable,
    /// Lists the hot functions of the branch from a report of `stop-slop-stand run`.
    Hot(HotArgs),
    /// Lists the rules.
    Rules {
        /// Prints JSON with the message, the agent hint and whether the rule is active here.
        #[arg(long)]
        json: bool,
        /// Indents the JSON by 2 spaces, for a person to read.
        #[arg(long, requires = "json")]
        pretty: bool,
    },
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub(crate) enum BasisArg {
    /// The owner of the code said so; the reason quotes them.
    Owner,
    /// A convention of the project allows it; the reason names its file and section.
    Convention,
    /// Code outside the project forces it; the reason names the outside type or API.
    Contract,
}

impl From<BasisArg> for Basis {
    fn from(arg: BasisArg) -> Basis {
        match arg {
            BasisArg::Owner => Basis::Owner,
            BasisArg::Convention => Basis::Convention,
            BasisArg::Contract => Basis::Contract,
        }
    }
}

#[derive(Debug, Default, Args)]
pub(crate) struct CheckArgs {
    /// The base branch or commit; searched when not given.
    #[arg(long, conflicts_with_all = ["files", "all"])]
    pub(crate) base: Option<String>,
    /// Reads the files from git at this revision instead of the disk.
    #[arg(long, requires = "base", conflicts_with = "fix")]
    pub(crate) rev: Option<String>,
    /// Checks only these files.
    #[arg(long, num_args = 1.., conflicts_with = "all")]
    pub(crate) files: Vec<PathBuf>,
    /// Checks every file of the repository.
    #[arg(long)]
    pub(crate) all: bool,
    /// Fetches this pull request and checks its head against `origin/<base>`.
    #[arg(long, conflicts_with_all = ["base", "rev", "files", "all", "fix"])]
    pub(crate) pr: Option<u32>,
    /// Applies the fixes of the rules that have one, then checks the files again.
    #[arg(long)]
    pub(crate) fix: bool,
    /// Prints JSON for an agent.
    #[arg(long)]
    pub(crate) json: bool,
    /// Indents the JSON by 2 spaces, for a person to read.
    #[arg(long, requires = "json")]
    pub(crate) pretty: bool,
}

#[derive(Debug, Args)]
pub(crate) struct HotArgs {
    /// The `report.json` of the run.
    pub(crate) report: PathBuf,
    /// The base branch or commit; searched when not given.
    #[arg(long)]
    pub(crate) base: Option<String>,
    /// Prints JSON for an agent.
    #[arg(long)]
    pub(crate) json: bool,
    /// Indents the JSON by 2 spaces, for a person to read.
    #[arg(long, requires = "json")]
    pub(crate) pretty: bool,
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::Command;

    #[test]
    fn flags_are_consistent() {
        Command::command().debug_assert();
    }
}
