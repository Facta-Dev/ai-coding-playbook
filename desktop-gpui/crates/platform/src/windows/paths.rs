//! The Windows path rules — the known folders.
//!
//! `%APPDATA%` for the roaming data and the configuration, `%LOCALAPPDATA%`
//! for the local data and the cache, and `%PROGRAMDATA%` for the machine
//! wide files. The managed policy lives in the registry, not in a file,
//! so the policy path is resolved by the registry adapter.

use std::path::PathBuf;

use crate::traits::PlatformPaths;

/// The fallback directory name, per the Windows conventions.
const APP_DIR: &str = "acme";

/// The paths the known folders resolve to.
#[must_use]
pub fn resolve_paths() -> PlatformPaths {
    let roaming = known_folder("APPDATA").unwrap_or_else(|| PathBuf::from("."));
    let local = known_folder("LOCALAPPDATA").unwrap_or_else(|| PathBuf::from("."));
    PlatformPaths {
        data_dir: roaming.join(APP_DIR),
        config_dir: roaming.join(APP_DIR),
        log_dir: local.join(APP_DIR).join("Logs"),
        cache_dir: local.join(APP_DIR).join("Cache"),
    }
}

/// A known folder from the environment.
///
/// The app never reads the environment itself: the adapter does, and the
/// adapter is the only place that knows the variable names.
fn known_folder(variable: &str) -> Option<PathBuf> {
    std::env::var(variable)
        .ok()
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::known_folder;

    #[test]
    fn an_unset_known_folder_is_none() {
        assert_eq!(known_folder("A_VARIABLE_THAT_IS_NOT_SET"), None);
    }

    #[test]
    fn a_known_folder_is_none_when_the_variable_is_unset() {
        assert_eq!(
            known_folder("A_VARIABLE_THAT_IS_NOT_SET"),
            None,
            "the known folder must be None when unset"
        );
    }
}
