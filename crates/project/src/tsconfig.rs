use std::collections::{BTreeMap, BTreeSet, HashMap};

use camino::{Utf8Path, Utf8PathBuf};
use kit::serde::de::IgnoredAny;
use kit::serde::{Deserialize, Deserializer};
use repo::Snapshot;

use crate::ProjectError;

#[derive(Deserialize)]
#[serde(crate = "kit::serde", rename_all = "camelCase")]
struct TsConfig {
    extends: Option<Extends>,
    /// `null` counts as missing, as in TS.
    compiler_options: Option<CompilerOptions>,
}

#[derive(Deserialize)]
#[serde(crate = "kit::serde", untagged)]
enum Extends {
    One(String),
    Many(Vec<String>),
}

#[derive(Deserialize)]
#[serde(crate = "kit::serde")]
struct CompilerOptions {
    /// The outer `None` is a missing key, the inner one is `null`: in TS a `null` drops the
    /// inherited `paths`.
    #[serde(default, deserialize_with = "present")]
    paths: Option<Option<BTreeMap<String, IgnoredAny>>>,
    #[serde(flatten)]
    returns: Returns,
}

/// The options that make `tsc` report a function that can end without its `return`.
#[derive(Clone, Copy, Default, Deserialize)]
#[serde(crate = "kit::serde", rename_all = "camelCase")]
struct Returns {
    strict: Option<bool>,
    strict_null_checks: Option<bool>,
    no_implicit_returns: Option<bool>,
}

impl Returns {
    /// Each option by itself, as in TS.
    fn or(self, base: Returns) -> Returns {
        Returns {
            strict: self.strict.or(base.strict),
            strict_null_checks: self.strict_null_checks.or(base.strict_null_checks),
            no_implicit_returns: self.no_implicit_returns.or(base.no_implicit_returns),
        }
    }

    /// `false` only when an option turns the check off. A config without any of them counts as
    /// checked: `strict` is on by default since TypeScript 6, and a config of a package, which is
    /// not read, usually turns it on. So an older project that sets none of them is trusted too.
    fn are_checked(self) -> bool {
        self.no_implicit_returns == Some(true)
            || self.strict_null_checks.or(self.strict) != Some(false)
    }
}

/// What the rules ask of a `tsconfig.json`.
#[derive(Debug)]
pub(crate) struct TsFacts {
    /// Sorted keys of `paths`.
    pub(crate) aliases: Vec<String>,
    pub(crate) checks_returns: bool,
}

/// Plain `Option` reads `null` as a missing key.
fn present<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    value: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(value).map(Some)
}

struct Config {
    /// Sorted keys of `paths`, none for `null`; `None` when the config has no `paths` key.
    paths: Option<Vec<String>>,
    returns: Returns,
    /// Repo paths of the local `extends`, in their order.
    extends: Vec<Utf8PathBuf>,
}

/// The options of a config together with those of its local `extends`.
#[derive(Clone, Copy, Default)]
struct Options<'c> {
    paths: Option<&'c [String]>,
    returns: Returns,
}

/// The facts of each config in `found`, in its order. What a config does not set comes from its
/// local `extends`; their targets are read one level at a time, all configs at once, and each
/// config is read and resolved once.
pub(crate) fn facts(
    snapshot: &Snapshot,
    found: Vec<(Utf8PathBuf, Vec<u8>)>,
) -> Result<Vec<TsFacts>, ProjectError> {
    let roots: Vec<Utf8PathBuf> = found.iter().map(|(path, _)| path.clone()).collect();
    let mut configs: HashMap<Utf8PathBuf, Option<Config>> = HashMap::new();
    let mut level: Vec<(Utf8PathBuf, Option<Vec<u8>>)> = found
        .into_iter()
        .map(|(path, bytes)| (path, Some(bytes)))
        .collect();
    while !level.is_empty() {
        let mut targets = BTreeSet::new();
        for (path, bytes) in level {
            let config = bytes.map(|bytes| parse(&path, bytes)).transpose()?;
            if let Some(config) = &config {
                targets.extend(config.extends.iter().cloned());
            }
            configs.insert(path, config);
        }
        let targets: Vec<Utf8PathBuf> = targets
            .into_iter()
            .filter(|target| !configs.contains_key(target))
            .collect();
        let bytes = snapshot.read(&targets)?;
        level = targets.into_iter().zip(bytes).collect();
    }
    let mut resolved = HashMap::new();
    Ok(roots
        .iter()
        .map(|root| {
            let options = options_of(root, &configs, &mut resolved);
            TsFacts {
                aliases: options.paths.unwrap_or_default().to_vec(),
                checks_returns: options.returns.are_checked(),
            }
        })
        .collect())
}

fn parse(path: &Utf8Path, bytes: Vec<u8>) -> Result<Config, ProjectError> {
    let json: TsConfig = crate::json(path, bytes)?;
    let extends = match json.extends {
        None => Vec::new(),
        Some(Extends::One(one)) => vec![one],
        Some(Extends::Many(many)) => many,
    };
    let dir = crate::dir_of(path.as_str());
    let options = json.compiler_options;
    Ok(Config {
        returns: options
            .as_ref()
            .map(|options| options.returns)
            .unwrap_or_default(),
        paths: options
            .and_then(|options| options.paths)
            .map(|paths| paths.map_or_else(Vec::new, |paths| paths.into_keys().collect())),
        extends: extends
            .iter()
            .filter_map(|extends| resolve(dir, extends))
            .map(Utf8PathBuf::from)
            .collect(),
    })
}

/// An own option replaces the inherited one, `paths` whole, as in TS; of several `extends` the
/// last one with the option wins. A missing config or a cycle sets none.
fn options_of<'c>(
    path: &Utf8Path,
    configs: &'c HashMap<Utf8PathBuf, Option<Config>>,
    resolved: &mut HashMap<Utf8PathBuf, Options<'c>>,
) -> Options<'c> {
    if let Some(&known) = resolved.get(path) {
        return known;
    }
    // Set before the walk: a cycle back to this config finds no options and stops.
    resolved.insert(path.to_owned(), Options::default());
    let Some(Some(config)) = configs.get(path) else {
        return Options::default();
    };
    let mut options = Options {
        paths: config.paths.as_deref(),
        returns: config.returns,
    };
    for target in config.extends.iter().rev() {
        let base = options_of(target, configs, resolved);
        options.paths = options.paths.or(base.paths);
        options.returns = options.returns.or(base.returns);
    }
    resolved.insert(path.to_owned(), options);
    options
}

/// The repo path of a local `extends` of a config in `dir`, or `None` for a package, an
/// absolute path or a path out of the repo. TS turns `\` into `/` first. It also tries the
/// path as is before adding `.json`, but a config without the extension is rare, and the
/// second candidate would cost one more read.
fn resolve(dir: &str, extends: &str) -> Option<String> {
    let extends = extends.replace('\\', "/");
    if !extends.starts_with("./") && !extends.starts_with("../") {
        return None;
    }
    let mut parts: Vec<&str> = dir.split('/').filter(|part| !part.is_empty()).collect();
    for part in extends.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            name => parts.push(name),
        }
    }
    let mut path = parts.join("/");
    if !path.ends_with(".json") {
        path.push_str(".json");
    }
    Some(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_follows_the_extends_from_the_folder_of_the_config() {
        assert_eq!(
            resolve("apps/x", "../../base.json").as_deref(),
            Some("base.json")
        );
        assert_eq!(
            resolve("apps/x", "./a/../b.json").as_deref(),
            Some("apps/x/b.json")
        );
        assert_eq!(resolve("", "./base").as_deref(), Some("base.json"));
        assert_eq!(
            resolve("apps/x", "..\\base.json").as_deref(),
            Some("apps/base.json")
        );
    }

    #[test]
    fn resolve_skips_what_is_not_a_local_file_of_the_repo() {
        assert_eq!(resolve("apps", "../../out.json"), None);
        assert_eq!(resolve("apps/x", "@tsconfig/node20/tsconfig.json"), None);
        assert_eq!(resolve("apps/x", "/abs.json"), None);
        assert_eq!(resolve("apps/x", "C:/abs.json"), None);
    }
}
