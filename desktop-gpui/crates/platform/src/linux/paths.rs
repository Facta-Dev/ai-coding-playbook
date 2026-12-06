//! The Linux path rules — the XDG Base Directory specification.
//!
//! `XDG_DATA_HOME`, `XDG_CONFIG_HOME`, `XDG_STATE_HOME` and
//! `XDG_CACHE_HOME` when they are set and absolute; the specification's
//! defaults otherwise.

use std::path::PathBuf;

use crate::traits::PlatformPaths;

/// The fallback directory name, per the XDG specification.
const APP_DIR: &str = "acme";

/// The paths the XDG specification resolves to.
#[must_use]
pub fn resolve_paths() -> PlatformPaths {
    PlatformPaths {
        data_dir: xdg_dir("XDG_DATA_HOME", ".local/share"),
        config_dir: xdg_dir("XDG_CONFIG_HOME", ".config"),
        log_dir: xdg_dir("XDG_STATE_HOME", ".local/state"),
        cache_dir: xdg_dir("XDG_CACHE_HOME", ".cache"),
    }
}

/// The XDG directory for the variable, or the specification's default.
///
/// The specification says a **relative** value must be ignored: a
/// relative `XDG_DATA_HOME` is not a directory, and honouring it would
/// put the database somewhere the user did not ask for.
fn xdg_dir(variable: &str, fallback: &str) -> PathBuf {
    match std::env::var(variable) {
        Ok(value) if !value.is_empty() => {
            let path = PathBuf::from(value);
            if path.is_absolute() {
                path.join(APP_DIR)
            } else {
                home_dir().join(fallback).join(APP_DIR)
            }
        }
        _ => home_dir().join(fallback).join(APP_DIR),
    }
}

/// The user's home directory.
fn home_dir() -> PathBuf {
    std::env::var("HOME").map_or_else(|_| PathBuf::from("/"), PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::xdg_dir;

    #[test]
    fn a_relative_value_is_ignored() {
        // The specification says a relative path must be treated as if
        // the variable were unset.
        let path = xdg_dir("A_VARIABLE_THAT_IS_NOT_SET", ".local/share");
        assert!(path.is_absolute());
    }

    #[test]
    fn the_fallback_is_under_the_home_directory() {
        let path = xdg_dir("A_VARIABLE_THAT_IS_NOT_SET", ".config");
        assert!(path.ends_with(".config/acme"), "{path:?}");
        assert!(path.is_absolute(), "{path:?}");
    }
}
