//! The OS adapter traits — the boundary the rest of the app talks to.
//!
//! The path semantics differ per OS and only the adapter knows them, so
//! the window bounds and the cache live behind these traits and never in
//! a path built at the call site.
//!
//! The traits are **portable**: they name no OS type and no OS
//! constant. The per-OS implementations live in `macos/`, `linux/` and
//! `windows/`, and they are the ONLY place in the tree where
//! `#[cfg(target_os = ...)]` appears.

use std::path::PathBuf;

/// The directories the app uses.
///
/// The app never builds a path itself: it asks the adapter, and the
/// adapter answers with the path the OS expects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlatformPaths {
    /// Where the app keeps its data (the database, the cache).
    pub data_dir: PathBuf,
    /// Where the app keeps its configuration.
    pub config_dir: PathBuf,
    /// Where the app keeps the logs.
    pub log_dir: PathBuf,
    /// Where the OS keeps the app's cache, when it has one.
    pub cache_dir: PathBuf,
}

impl PlatformPaths {
    /// The paths the adapter resolved.
    #[must_use]
    pub fn new(
        data_dir: impl Into<PathBuf>,
        config_dir: impl Into<PathBuf>,
        log_dir: impl Into<PathBuf>,
        cache_dir: impl Into<PathBuf>,
    ) -> Self {
        Self {
            data_dir: data_dir.into(),
            config_dir: config_dir.into(),
            log_dir: log_dir.into(),
            cache_dir: cache_dir.into(),
        }
    }

    /// The file the app's database lives in.
    #[must_use]
    pub fn database_file(&self, name: &str) -> PathBuf {
        self.data_dir.join(name)
    }
}

/// How the shell is opened.
///
/// The app never spawns a process itself: it asks the adapter, and the
/// adapter knows the OS's way of opening a URL or a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShellTarget {
    /// A URL the OS opens in the default browser.
    Url(String),
    /// A file the OS opens with its default handler.
    File(PathBuf),
}

/// The shell adapter.
pub trait PlatformShell {
    /// Open the target with the OS's default handler.
    ///
    /// # Errors
    ///
    /// Returns an error when the OS refuses to open the target.
    fn open(&self, target: &ShellTarget) -> Result<(), String>;
}

/// The notification adapter.
///
/// The app asks for a notification; whether the OS shows a banner, a
/// toast or nothing at all is the adapter's business.
pub trait PlatformNotifications {
    /// Whether the OS can show a notification right now.
    ///
    /// The app uses this to decide whether to fall back to an in-window
    /// banner instead of silently showing nothing.
    fn are_supported(&self) -> bool;

    /// Show a notification.
    ///
    /// # Errors
    ///
    /// Returns an error when the OS refuses.
    fn notify(&self, title: &str, body: &str) -> Result<(), String>;
}

/// The tray adapter.
///
/// The tray is optional: a headless session has none, and the app must
/// not fail to start because of it.
pub trait PlatformTray {
    /// Whether the OS provides a tray at all.
    fn is_available(&self) -> bool;

    /// Set the tooltip the tray shows.
    ///
    /// # Errors
    ///
    /// Returns an error when the OS refuses.
    fn set_tooltip(&self, tooltip: &str) -> Result<(), String>;
}

/// Why an OS adapter could not do what it was asked.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PlatformError {
    /// The OS has no such facility (a headless session has no tray).
    #[error("the platform does not provide this facility")]
    Unsupported,
    /// The OS refused the operation.
    #[error("the platform refused the operation: {0}")]
    Refused(String),
}

#[cfg(test)]
mod tests {
    use super::{PlatformPaths, ShellTarget};
    use std::path::PathBuf;

    #[test]
    fn the_database_file_lives_in_the_data_directory() {
        let paths = PlatformPaths::new("/data", "/config", "/logs", "/cache");
        assert_eq!(
            paths.database_file("app.sqlite"),
            PathBuf::from("/data/app.sqlite")
        );
    }

    #[test]
    fn the_shell_target_carries_what_it_opens() {
        assert_eq!(
            ShellTarget::Url("https://example.com".to_string()),
            ShellTarget::Url("https://example.com".to_string())
        );
        assert_ne!(
            ShellTarget::Url("https://example.com".to_string()),
            ShellTarget::File(PathBuf::from("/tmp/a"))
        );
    }
}
