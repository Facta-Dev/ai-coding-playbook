//! Platform paths: the only OS-specific code in the crate.
//!
//! Config, data, cache and state directories, per the OS matrix in
//! `PLAYBOOK_CLI_RUST.md` section 6.1:
//!
//! | | Linux | macOS | Windows |
//! | --- | --- | --- | --- |
//! | config | `$XDG_CONFIG_HOME` | `~/Library/Application Support` | `%APPDATA%` |
//! | data | `$XDG_DATA_HOME` | `~/Library/Application Support` | `%APPDATA%` |
//! | cache | `$XDG_CACHE_HOME` | `~/Library/Caches` | `%LOCALAPPDATA%` |
//! | state | `$XDG_STATE_HOME` | `~/Library/Logs` | `%LOCALAPPDATA%` |
//!
//! ponytail: the OS-policy reader (managed policy from `/etc`,
//! `/Library/Application Support`, `%PROGRAMDATA%` or the Windows registry)
//! is **not wired**. `config list` says so rather than implying a policy
//! that is not read.

use std::path::PathBuf;

/// The resolved per-OS directory set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paths {
    /// The user configuration directory.
    pub config_dir: PathBuf,
    /// The user data directory.
    pub data_dir: PathBuf,
    /// The cache directory.
    pub cache_dir: PathBuf,
    /// The state directory.
    pub state_dir: PathBuf,
}

/// The application name used in the directory names.
///
/// ponytail: the `<app>` placeholder, so `scripts/rename.sh` rewrites it
/// together with the rest of the template. A literal name would survive the
/// rename and the product would read another product's directories.
pub const APP_DIR_NAME: &str = "<app>";

/// Resolve the platform directories for the given app name.
///
/// `home` is the user's home directory; the caller supplies it so the
/// function stays testable without touching the environment.
#[must_use]
pub fn resolve(app_name: &str, home: &std::path::Path) -> Paths {
    #[cfg(target_os = "windows")]
    {
        let appdata = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join("AppData").join("Roaming"));
        let local = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join("AppData").join("Local"));
        Paths {
            config_dir: appdata.join(app_name),
            data_dir: appdata.join(app_name),
            cache_dir: local.join(app_name).join("Cache"),
            state_dir: local.join(app_name).join("State"),
        }
    }

    #[cfg(target_os = "macos")]
    {
        let support = home.join("Library").join("Application Support");
        Paths {
            config_dir: support.join(app_name),
            data_dir: support.join(app_name),
            cache_dir: home.join("Library").join("Caches").join(app_name),
            state_dir: home.join("Library").join("Logs").join(app_name),
        }
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let xdg =
            |var: &str, fallback: PathBuf| std::env::var_os(var).map_or(fallback, PathBuf::from);
        Paths {
            config_dir: xdg("XDG_CONFIG_HOME", home.join(".config")).join(app_name),
            data_dir: xdg("XDG_DATA_HOME", home.join(".local").join("share")).join(app_name),
            cache_dir: xdg("XDG_CACHE_HOME", home.join(".cache")).join(app_name),
            state_dir: xdg("XDG_STATE_HOME", home.join(".local").join("state")).join(app_name),
        }
    }
}

/// The managed-policy locations this platform would read, if it were wired.
///
/// Listed for `doctor` output; the reader is not implemented.
#[must_use]
pub fn managed_policy_locations() -> Vec<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        let program_data = std::env::var_os("PROGRAMDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(r"C:\ProgramData"));
        vec![
            program_data
                .join(APP_DIR_NAME)
                .join("managed-settings.json"),
        ]
    }

    #[cfg(target_os = "macos")]
    {
        vec![
            PathBuf::from("/Library/Application Support")
                .join(APP_DIR_NAME)
                .join("managed-settings.json"),
        ]
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        vec![
            PathBuf::from("/etc")
                .join(APP_DIR_NAME)
                .join("managed-settings.json"),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_directory_is_under_the_app_name() {
        let home = std::path::Path::new("/home/tester");
        let paths = resolve(APP_DIR_NAME, home);
        for dir in [
            &paths.config_dir,
            &paths.data_dir,
            &paths.cache_dir,
            &paths.state_dir,
        ] {
            assert!(
                dir.components().any(|c| c.as_os_str() == APP_DIR_NAME),
                "{dir:?}"
            );
        }
    }

    #[test]
    fn the_policy_location_is_absolute() {
        for loc in managed_policy_locations() {
            assert!(loc.is_absolute(), "{loc:?}");
        }
    }
}
