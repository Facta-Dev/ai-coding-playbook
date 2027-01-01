//! platform — the OS adapters of the `<app>` desktop app.
//!
//! `PlatformPaths`, `PlatformShell`, `PlatformNotifications` and
//! `PlatformTray` plus the per-OS implementations.
//!
//! The layer rule (core invariant #9): `#[cfg(target_os = ...)]` is
//! confined to **this crate** and to the packaging scripts. Nothing else
//! in the tree branches on the operating system, so the portable crates
//! stay portable and the default gate runs on any runner.
//!
//! The traits themselves are portable: they name no OS type and no OS
//! constant, so a crate that depends on `platform` compiles everywhere.

#![forbid(unsafe_code)]

pub mod traits;

#[cfg(target_os = "linux")]
pub mod linux;

#[cfg(target_os = "macos")]
pub mod macos;

#[cfg(target_os = "windows")]
pub mod windows;

pub use traits::{
    PlatformError, PlatformNotifications, PlatformPaths, PlatformShell, PlatformTray,
};

/// The paths the current OS resolves to.
///
/// The app asks the adapter; it never builds a path itself.
#[must_use]
pub fn paths() -> PlatformPaths {
    #[cfg(target_os = "linux")]
    {
        linux::paths::resolve_paths()
    }
    #[cfg(target_os = "macos")]
    {
        macos::paths::resolve_paths()
    }
    #[cfg(target_os = "windows")]
    {
        windows::paths::resolve_paths()
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        // An unsupported target still compiles: the kit's gates run on
        // Linux, macOS and Windows, and a freebsd build must not fail to
        // compile over a path.
        PlatformPaths::new(".", ".", ".", ".")
    }
}

#[cfg(test)]
mod tests {
    use super::paths;

    #[test]
    fn the_paths_are_absolute_on_a_supported_target() {
        let paths = paths();
        #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
        assert!(
            paths.data_dir.is_absolute(),
            "the data directory must be absolute: {:?}",
            paths.data_dir
        );
    }

    #[test]
    fn the_database_file_lives_under_the_data_directory() {
        let paths = paths();
        assert!(
            paths
                .database_file("app.sqlite")
                .starts_with(&paths.data_dir)
        );
    }
}
