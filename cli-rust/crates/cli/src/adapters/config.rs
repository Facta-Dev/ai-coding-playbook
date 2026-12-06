//! The outbound adapter that implements the config source chain.
//!
//! It reads the real sources — the user file, the project file, the
//! project-local file, the environment — and hands them to the core
//! resolver, which owns the precedence contract (`PLAYBOOK_CLI_RUST.md`
//! section 8.1).
//!
//! ponytail: the **managed-policy reader is not wired**. The OS-policy
//! locations are listed by `paths::managed_policy_locations()` for `doctor`,
//! but nothing reads them, so `config list` reports managed policy as
//! unavailable instead of implying a policy that is not read.

use cli_core::config::{ConfigResolver, LayerSource, ResolvedConfig};
use serde_json::{Map, Value};
use std::path::Path;

use crate::adapters::paths::APP_DIR_NAME;

/// The sources the adapter reads.
#[derive(Debug, Clone)]
pub struct ConfigSources {
    /// The user-level config file.
    pub user_file: Option<std::path::PathBuf>,
    /// The project config file (`.<app>/settings.json`).
    pub project_file: Option<std::path::PathBuf>,
    /// The project-local override file (`.<app>/settings.local.json`).
    pub project_local_file: Option<std::path::PathBuf>,
    /// The environment variables to consider, already filtered by prefix.
    pub env: Vec<(String, String)>,
}

impl ConfigSources {
    /// Discover the sources for the given directories.
    ///
    /// `project_dir` is the current working directory; the project files
    /// live in `.<app>/` under it.
    #[must_use]
    pub fn discover(config_dir: &Path, project_dir: &Path, env: Vec<(String, String)>) -> Self {
        let app_dir = project_dir.join(format!(".{APP_DIR_NAME}"));
        Self {
            user_file: Some(config_dir.join("settings.json")),
            project_file: Some(app_dir.join("settings.json")),
            project_local_file: Some(app_dir.join("settings.local.json")),
            env,
        }
    }
}

/// Read one JSON config file. A missing file is an empty layer, not an error.
fn read_layer(path: &Path) -> Map<String, Value> {
    let Ok(text) = std::fs::read_to_string(path) else {
        return Map::new();
    };
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        // A malformed config file is ignored here; `doctor` reports it.
        return Map::new();
    };
    value.as_object().cloned().unwrap_or_default()
}

/// The environment-variable prefix: `<APP>_<KEY>` becomes the key `<KEY>`.
///
/// ponytail: the prefix is the `<APP>` placeholder, so `scripts/rename.sh`
/// rewrites it together with the rest of the template. A literal prefix
/// would survive the rename and the product would ignore the variables its
/// own `.env.example` documents.
pub const ENV_PREFIX: &str = "<APP>_";

/// Read the environment layer: `<APP>_<KEY>` becomes the key `<KEY>` in
/// lower camel case.
fn env_layer(env: &[(String, String)]) -> Map<String, Value> {
    let mut out = Map::new();
    for (name, value) in env {
        let Some(rest) = name.strip_prefix(ENV_PREFIX) else {
            continue;
        };
        if rest.is_empty() {
            continue;
        }
        let key = rest.to_ascii_lowercase();
        out.insert(key, Value::String(value.clone()));
    }
    out
}

/// Resolve the configuration from the real sources.
///
/// The layers are passed to the core resolver **weakest first**: defaults,
/// user, project, project-local, env. The CLI-flag layer is the caller's
/// (it knows the flags) and is passed separately.
#[must_use]
pub fn resolve(sources: &ConfigSources, cli_flags: &Map<String, Value>) -> ResolvedConfig {
    let mut layers: Vec<(LayerSource, Map<String, Value>)> = Vec::new();

    layers.push((LayerSource::Default, Map::new()));
    if let Some(path) = &sources.user_file {
        layers.push((LayerSource::User, read_layer(path)));
    }
    if let Some(path) = &sources.project_file {
        layers.push((LayerSource::Project, read_layer(path)));
    }
    if let Some(path) = &sources.project_local_file {
        layers.push((LayerSource::ProjectLocal, read_layer(path)));
    }
    layers.push((LayerSource::Env, env_layer(&sources.env)));
    if !cli_flags.is_empty() {
        layers.push((LayerSource::CliFlag, cli_flags.clone()));
    }

    // The managed-policy layer is not wired yet: the OS-policy reader is
    // out of the first slice, so the resolver gets an empty policy map.
    ConfigResolver::new().resolve(&layers, &Map::new())
}

/// The environment variables of the current process, filtered to `<APP>_`.
///
/// ponytail: `std::env::vars` is the only way to read the environment; the
/// core never touches it.
#[must_use]
pub fn current_env() -> Vec<(String, String)> {
    std::env::vars()
        .filter(|(k, _)| k.starts_with(ENV_PREFIX))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_env_prefix_becomes_the_key() {
        let env = vec![
            (format!("{ENV_PREFIX}PROFILE"), "prod".to_owned()),
            (
                format!("{ENV_PREFIX}API_URL"),
                "https://example.invalid".to_owned(),
            ),
            ("OTHER".to_owned(), "ignored".to_owned()),
        ];
        let layer = env_layer(&env);
        assert_eq!(
            layer.get("profile"),
            Some(&Value::String("prod".to_owned()))
        );
        assert_eq!(
            layer.get("api_url"),
            Some(&Value::String("https://example.invalid".to_owned()))
        );
        assert!(!layer.contains_key("other"));
    }

    #[test]
    fn a_missing_file_is_an_empty_layer() {
        let layer = read_layer(Path::new("/nonexistent/myapp/settings.json"));
        assert!(layer.is_empty());
    }
}
