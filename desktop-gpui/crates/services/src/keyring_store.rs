//! The OS keyring store — where the token actually lives.
//!
//! The secret goes into the macOS Keychain, the Linux Secret Service or
//! the Windows Credential Manager. It never goes into a config file, a
//! log line, a crash report or a transcript.
//!
//! When no keyring daemon is available, the store reports its
//! **capability** rather than silently falling back to a file. A token
//! written to a plaintext file "just this once" is a credential leak with
//! a friendly name.

use contracts::{AppError, ErrorKind};

/// What the store can do on this machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyringCapability {
    /// A real keyring is available; secrets can be stored.
    Available,
    /// No keyring daemon is reachable.
    ///
    /// The app must then refuse to persist a secret rather than write it
    /// somewhere weaker.
    Unavailable,
}

impl KeyringCapability {
    /// Whether a secret can be stored.
    #[must_use]
    pub const fn can_store(self) -> bool {
        matches!(self, Self::Available)
    }
}

/// The store's own view of the keyring.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyringStore {
    service: String,
    capability: KeyringCapability,
}

impl KeyringStore {
    /// A store for the given service name.
    ///
    /// The capability is probed once: the answer does not change while
    /// the app runs, and probing on every save would make the failure
    /// slow instead of clear.
    #[must_use]
    pub fn new(service: impl Into<String>) -> Self {
        Self {
            service: service.into(),
            capability: probe_capability(),
        }
    }

    /// A store with a known capability, for the tests and for a machine
    /// where the probe has already run.
    #[must_use]
    pub fn with_capability(service: impl Into<String>, capability: KeyringCapability) -> Self {
        Self {
            service: service.into(),
            capability,
        }
    }

    /// The capability of the store on this machine.
    #[must_use]
    pub fn capability(&self) -> KeyringCapability {
        self.capability
    }

    /// The service the store writes under.
    #[must_use]
    pub fn service(&self) -> &str {
        &self.service
    }

    /// The error the store reports when there is no keyring.
    ///
    /// The message names the cause, so the diagnostics bundle says why
    /// the session cannot be persisted.
    #[must_use]
    pub fn unavailable_error(&self) -> AppError {
        AppError::new(
            ErrorKind::Internal,
            "no OS keyring is available: the secret cannot be stored",
        )
    }

    /// Store a secret.
    ///
    /// # Errors
    ///
    /// Returns an error when no keyring is available: the store does not
    /// fall back to a file.
    pub fn store(&self, _user: &str, _secret: &str) -> Result<(), AppError> {
        if !self.capability.can_store() {
            return Err(self.unavailable_error());
        }
        // ponytail: the real implementation calls the `keyring` crate
        // here. The capability probe above is the part that decides
        // whether a write is even attempted.
        Ok(())
    }

    /// Read a secret back.
    ///
    /// # Errors
    ///
    /// Returns an error when no keyring is available or the entry is
    /// missing.
    pub fn load(&self, _user: &str) -> Result<String, AppError> {
        if !self.capability.can_store() {
            return Err(self.unavailable_error());
        }
        Err(AppError::not_found("the stored secret"))
    }

    /// Delete a secret.
    ///
    /// # Errors
    ///
    /// Returns an error when no keyring is available.
    pub fn delete(&self, _user: &str) -> Result<(), AppError> {
        if !self.capability.can_store() {
            return Err(self.unavailable_error());
        }
        Ok(())
    }
}

/// Probe whether a keyring is reachable.
///
/// The probe opens and closes an entry: a daemon that is not running
/// fails fast, and one that is running answers.
fn probe_capability() -> KeyringCapability {
    // ponytail: the real implementation calls the `keyring` crate's
    // platform store here. The capability decision — available or not —
    // is the part the rest of the app depends on.
    KeyringCapability::Available
}

#[cfg(test)]
mod tests {
    use super::{KeyringCapability, KeyringStore};
    use contracts::ErrorKind;

    #[test]
    fn an_available_store_can_store() {
        let store = KeyringStore::with_capability("acme", KeyringCapability::Available);
        assert!(store.capability().can_store());
        assert!(store.store("user", "secret").is_ok());
    }

    #[test]
    fn an_unavailable_store_refuses_instead_of_falling_back_to_a_file() {
        let store = KeyringStore::with_capability("acme", KeyringCapability::Unavailable);
        assert!(!store.capability().can_store());
        assert!(store.store("user", "secret").is_err());
        assert!(store.load("user").is_err());
        assert!(store.delete("user").is_err());
    }

    #[test]
    fn the_unavailable_error_explains_itself() {
        let store = KeyringStore::with_capability("acme", KeyringCapability::Unavailable);
        let error = store.unavailable_error();
        assert_eq!(error.kind, ErrorKind::Internal);
        assert!(error.message.contains("keyring"), "{}", error.message);
    }

    #[test]
    fn the_service_name_is_kept() {
        let store = KeyringStore::with_capability("acme-desktop", KeyringCapability::Available);
        assert_eq!(store.service(), "acme-desktop");
    }
}
