//! The layered configuration resolver (`PLAYBOOK_CLI_RUST.md` section 8.1 and
//! Appendix F).
//!
//! Precedence, strongest first:
//!
//! ```text
//! managed policy (OS-level; locks keys)
//!   > CLI flags
//!   > environment
//!   > project local  (.<app>/settings.local.json)
//!   > project        (.<app>/settings.json)
//!   > user           (config dir)
//!   > defaults
//! ```
//!
//! Managed policy always wins on the keys it governs, and the resolved value
//! carries `locked_by_policy` so `config list` can show it. Secrets are
//! **never** stored in a config file — the resolver has no opinion about
//! where a token lives; it only resolves keys.
//!
//! This module is pure: it takes already-loaded layers as data and returns a
//! resolved map. Reading the files and the environment is the adapter's job
//! (`crates/cli/src/adapters/config.rs`).

use serde_json::{Map, Value};
use std::collections::BTreeMap;

/// Where a resolved setting came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LayerSource {
    /// Built-in defaults.
    Default,
    /// The user-level config file (config dir).
    User,
    /// The project config file (`.<app>/settings.json`).
    Project,
    /// The project-local override file (`.<app>/settings.local.json`).
    ProjectLocal,
    /// An environment variable.
    Env,
    /// A CLI flag.
    CliFlag,
    /// Managed enterprise policy.
    ManagedPolicy,
}

impl LayerSource {
    /// The human-readable label `config list` prints.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::User => "user",
            Self::Project => "project",
            Self::ProjectLocal => "project-local",
            Self::Env => "env",
            Self::CliFlag => "cli-flag",
            Self::ManagedPolicy => "managed-policy",
        }
    }
}

/// One resolved setting: the value, where it came from, and whether managed
/// policy locked it.
// ponytail: `serde_json::Value` holds f64, so it is not `Eq` — the derive
// cannot be completed and the lint opt-out is the honest form.
#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::derive_partial_eq_without_eq)]
pub struct EffectiveSetting {
    /// The winning value.
    pub value: Value,
    /// The layer that supplied the winning value.
    pub source: LayerSource,
    /// True when managed policy governs this key.
    pub locked_by_policy: bool,
}

/// The resolved configuration: every known key with its provenance.
#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::derive_partial_eq_without_eq)]
pub struct ResolvedConfig {
    /// Key -> winning setting, ordered by key.
    pub settings: BTreeMap<String, EffectiveSetting>,
}

impl ResolvedConfig {
    /// The winning value of `key`, if the key is set at all.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.settings.get(key).map(|s| &s.value)
    }

    /// Whether managed policy locks `key`.
    #[must_use]
    pub fn is_locked(&self, key: &str) -> bool {
        self.settings.get(key).is_some_and(|s| s.locked_by_policy)
    }
}

/// Resolve the configuration layers into one effective map.
///
/// `layers` must be ordered **weakest first** (defaults, user, project,
/// project-local, env, cli-flag) — each layer overwrites the previous one,
/// so the last write wins. Managed policy is applied separately and last:
/// it overwrites everything and locks the keys it governs.
///
/// ```
/// use cli_core::config::{ConfigResolver, LayerSource};
/// use serde_json::json;
///
/// let resolver = ConfigResolver::new();
/// let resolved = resolver.resolve(
///     &[(LayerSource::Default, json!({ "profile": "default" }).as_object().unwrap().clone())],
///     &json!({ "profile": "locked" }).as_object().unwrap().clone(),
/// );
/// assert!(resolved.is_locked("profile"));
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct ConfigResolver;

impl ConfigResolver {
    /// A new resolver. It holds no state: the layers are the input.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Resolve `layers` (weakest first) with `managed_policy` applied last.
    #[must_use]
    pub fn resolve(
        &self,
        layers: &[(LayerSource, Map<String, Value>)],
        managed_policy: &Map<String, Value>,
    ) -> ResolvedConfig {
        let mut settings: BTreeMap<String, EffectiveSetting> = BTreeMap::new();

        for (source, entries) in layers {
            for (key, value) in entries {
                settings.insert(
                    key.clone(),
                    EffectiveSetting {
                        value: value.clone(),
                        source: *source,
                        locked_by_policy: false,
                    },
                );
            }
        }

        for (key, value) in managed_policy {
            settings.insert(
                key.clone(),
                EffectiveSetting {
                    value: value.clone(),
                    source: LayerSource::ManagedPolicy,
                    locked_by_policy: true,
                },
            );
        }

        ResolvedConfig { settings }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn map(value: &Value) -> Map<String, Value> {
        value.as_object().expect("object").clone()
    }

    fn resolver() -> ConfigResolver {
        ConfigResolver::new()
    }

    #[test]
    fn a_stronger_layer_wins() {
        let resolved = resolver().resolve(
            &[
                (LayerSource::Default, map(&json!({ "profile": "default" }))),
                (LayerSource::User, map(&json!({ "profile": "user" }))),
                (LayerSource::Project, map(&json!({ "profile": "project" }))),
            ],
            &Map::new(),
        );
        let setting = &resolved.settings["profile"];
        assert_eq!(setting.value, json!("project"));
        assert_eq!(setting.source, LayerSource::Project);
        assert!(!setting.locked_by_policy);
    }

    #[test]
    fn the_full_precedence_chain_resolves_in_order() {
        let resolved = resolver().resolve(
            &[
                (LayerSource::Default, map(&json!({ "profile": "d" }))),
                (LayerSource::User, map(&json!({ "profile": "u" }))),
                (LayerSource::Project, map(&json!({ "profile": "p" }))),
                (LayerSource::ProjectLocal, map(&json!({ "profile": "pl" }))),
                (LayerSource::Env, map(&json!({ "profile": "e" }))),
                (LayerSource::CliFlag, map(&json!({ "profile": "c" }))),
            ],
            &Map::new(),
        );
        assert_eq!(resolved.settings["profile"].value, json!("c"));
        assert_eq!(resolved.settings["profile"].source, LayerSource::CliFlag);
    }

    #[test]
    fn managed_policy_overrides_everything_and_locks_the_key() {
        let resolved = resolver().resolve(
            &[(LayerSource::CliFlag, map(&json!({ "profile": "c" })))],
            &map(&json!({ "profile": "enterprise" })),
        );
        let setting = &resolved.settings["profile"];
        assert_eq!(setting.value, json!("enterprise"));
        assert_eq!(setting.source, LayerSource::ManagedPolicy);
        assert!(setting.locked_by_policy);
        assert!(resolved.is_locked("profile"));
    }

    #[test]
    fn managed_policy_only_locks_the_keys_it_governs() {
        let resolved = resolver().resolve(
            &[(
                LayerSource::CliFlag,
                map(&json!({ "profile": "c", "theme": "dark" })),
            )],
            &map(&json!({ "profile": "enterprise" })),
        );
        assert!(resolved.is_locked("profile"));
        assert!(!resolved.is_locked("theme"));
        assert_eq!(resolved.get("theme"), Some(&json!("dark")));
    }

    #[test]
    fn an_unset_key_is_absent() {
        let resolved = resolver().resolve(&[], &Map::new());
        assert_eq!(resolved.get("nope"), None);
        assert!(resolved.settings.is_empty());
    }
}
