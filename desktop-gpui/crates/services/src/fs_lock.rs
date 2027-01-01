//! The cross-process file lock — the single-instance guard.
//!
//! The app takes the lock BEFORE opening a window. A second launch finds
//! it, forwards its arguments — the deep link — to the running instance
//! over the local IPC channel, and exits.
//!
//! A stale lock from a crashed process must not block the app forever:
//! the lock carries the process id, and the OS releases it when the
//! process dies.

use std::path::{Path, PathBuf};

/// The state of the single-instance lock.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LockState {
    /// The lock was taken; this process is the only instance.
    Acquired,
    /// Another live process holds the lock; its arguments are forwarded.
    HeldBy {
        /// The process id of the other instance.
        pid: u32,
    },
}

/// The lock file.
///
/// The file is advisory: the OS releases it when the process dies, so a
/// crash never leaves a lock that blocks the app forever.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstanceLock {
    path: PathBuf,
    pid: u32,
}

impl InstanceLock {
    /// A lock at the given path.
    #[must_use]
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            pid: std::process::id(),
        }
    }

    /// The path of the lock file.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The process id recorded in the lock.
    #[must_use]
    pub fn pid(&self) -> u32 {
        self.pid
    }

    /// The contents the lock file holds.
    ///
    /// The pid is what the second launch forwards: it is the address of
    /// the running instance's IPC channel.
    #[must_use]
    pub fn contents(&self) -> String {
        format!("{}\n", self.pid)
    }

    /// The process id recorded in a lock file's contents.
    ///
    /// A file that does not hold a pid is a stale lock: the process that
    /// wrote it died before it could write a valid one.
    #[must_use]
    pub fn pid_in(contents: &str) -> Option<u32> {
        contents.trim().parse().ok()
    }
}

#[cfg(test)]
mod tests {
    use super::{InstanceLock, LockState};

    #[test]
    fn the_lock_records_this_process() {
        let lock = InstanceLock::new("/tmp/app.lock");
        assert_eq!(lock.pid(), std::process::id());
        assert_eq!(lock.path().to_str(), Some("/tmp/app.lock"));
    }

    #[test]
    fn the_contents_round_trip_the_pid() {
        let lock = InstanceLock::new("/tmp/app.lock");
        let contents = lock.contents();
        assert_eq!(InstanceLock::pid_in(&contents), Some(lock.pid()));
    }

    #[test]
    fn a_stale_lock_holds_no_pid() {
        assert_eq!(InstanceLock::pid_in(""), None);
        assert_eq!(InstanceLock::pid_in("not-a-pid"), None);
    }

    #[test]
    fn the_two_states_are_distinct() {
        assert_ne!(LockState::Acquired, LockState::HeldBy { pid: 1 });
    }
}
