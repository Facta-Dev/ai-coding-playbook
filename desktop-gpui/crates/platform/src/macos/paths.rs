//! The macOS path rules — the Application Support layout.
//!
//! `~/Library/Application Support` for the data, `~/Library/Preferences`
//! for the configuration, `~/Library/Caches` for the cache and
//! `~/Library/Logs` for the logs.

use std::path::PathBuf;

use crate::traits::PlatformPaths;

/// The fallback directory name, per the macOS conventions.
const APP_DIR: &str = "acme";

/// The paths the macOS layout resolves to.
#[must_use]
pub fn resolve_paths() -> PlatformPaths {
    let library = home_dir().join("Library");
    PlatformPaths {
        data_dir: library.join("Application Support").join(APP_DIR),
        config_dir: library.join("Preferences").join(APP_DIR),
        log_dir: library.join("Logs").join(APP_DIR),
        cache_dir: library.join("Caches").join(APP_DIR),
    }
}

/// The user's home directory.
fn home_dir() -> PathBuf {
    std::env::var("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/"))
}

#[cfg(test)]
mod tests {
    use super::resolve_paths;

    #[test]
    fn the_paths_live_under_the_library_directory() {
        let paths = resolve_paths();
        assert!(paths.data_dir.ends_with("Library/Application Support/acme"));
        assert!(paths.config_dir.ends_with("Library/Preferences/acme"));
        assert!(paths.cache_dir.ends_with("Library/Caches/acme"));
        assert!(paths.log_dir.ends_with("Library/Logs/acme"));
    }
}
