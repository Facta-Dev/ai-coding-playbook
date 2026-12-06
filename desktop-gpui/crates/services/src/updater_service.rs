//! The updater — the Ed25519 verifier, the SHA-256 check and the
//! monotonicity rule.
//!
//! The updater verifies in this order and stops at the first failure:
//!
//! 1. the **signature** over the manifest's canonical bytes,
//! 2. the **hash** (SHA-256) over the downloaded artifact,
//! 3. the **monotonicity** of the version against the running one.
//!
//! Then it stages the new artifact, swaps on the next launch (a running
//! Windows `.exe` cannot be replaced in place) and keeps the previous
//! version until the new one has proven itself.

use contracts::{AppError, ErrorKind, UpdateManifest, Version};
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use sha2::{Digest, Sha256};

/// Why an update was refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum UpdateVerifyError {
    /// The signature was not valid hex.
    #[error("invalid signature hex")]
    InvalidSignatureHex,
    /// The signature did not verify against the canonical payload.
    #[error("signature verification failed")]
    InvalidSignature,
    /// The artifact's digest did not match the manifest.
    #[error("artifact digest mismatch")]
    HashMismatch,
    /// The artifact's size did not match the manifest.
    #[error("artifact size mismatch")]
    SizeMismatch,
    /// The candidate version is not newer than the running one.
    #[error("the update is a downgrade")]
    Downgrade,
}

impl From<UpdateVerifyError> for AppError {
    fn from(error: UpdateVerifyError) -> Self {
        match error {
            UpdateVerifyError::Downgrade => Self::new(ErrorKind::Validation, error.to_string()),
            UpdateVerifyError::HashMismatch | UpdateVerifyError::SizeMismatch => {
                Self::new(ErrorKind::Validation, error.to_string())
            }
            UpdateVerifyError::InvalidSignatureHex | UpdateVerifyError::InvalidSignature => {
                Self::new(ErrorKind::Internal, error.to_string())
            }
        }
    }
}

/// The bytes the signature covers.
///
/// The canonical payload is the tuple of the signed fields in a fixed
/// order. The signature is over **these bytes**, not over the JSON text:
/// a JSON encoder that reorders or re-spaces the fields would otherwise
/// break the signature.
#[must_use]
pub fn canonical_payload(manifest: &UpdateManifest) -> Vec<u8> {
    serde_json::to_vec(&(
        &manifest.version,
        &manifest.channel,
        &manifest.min_supported_version,
        &manifest.artifact.url,
        &manifest.artifact.sha256_hex,
        manifest.artifact.size_bytes,
    ))
    .unwrap_or_default()
}

/// Verify the manifest's signature.
///
/// # Errors
///
/// Returns an error when the signature is not valid hex or does not
/// verify against the canonical payload.
pub fn verify_manifest_signature(
    manifest: &UpdateManifest,
    verifying_key: &VerifyingKey,
) -> Result<(), UpdateVerifyError> {
    let signature_bytes =
        hex::decode(&manifest.signature_hex).map_err(|_| UpdateVerifyError::InvalidSignatureHex)?;
    let signature = Signature::from_slice(&signature_bytes)
        .map_err(|_| UpdateVerifyError::InvalidSignatureHex)?;

    verifying_key
        .verify(&canonical_payload(manifest), &signature)
        .map_err(|_| UpdateVerifyError::InvalidSignature)
}

/// Verify the downloaded artifact against the manifest.
///
/// # Errors
///
/// Returns an error when the size or the digest does not match.
pub fn verify_artifact_bytes(
    bytes: &[u8],
    expected_sha256_hex: &str,
    expected_size_bytes: u64,
) -> Result<(), UpdateVerifyError> {
    if bytes.len() as u64 != expected_size_bytes {
        return Err(UpdateVerifyError::SizeMismatch);
    }
    let actual_hex = hex::encode(Sha256::digest(bytes));
    if !actual_hex.eq_ignore_ascii_case(expected_sha256_hex) {
        return Err(UpdateVerifyError::HashMismatch);
    }
    Ok(())
}

/// Whether the candidate version may replace the running one.
///
/// The update must be **monotonic**: a version that is not newer is a
/// downgrade, and a downgrade is refused — a stale release server must
/// not be able to roll a user back onto a version with a known flaw.
#[must_use]
pub fn is_monotonic(current: &str, candidate: &str) -> bool {
    match (Version::parse(current), Version::parse(candidate)) {
        (Some(current), Some(candidate)) => candidate > current,
        // An unparsable version cannot be shown to be newer, so it is
        // refused.
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::{
        UpdateVerifyError, canonical_payload, is_monotonic, verify_artifact_bytes,
        verify_manifest_signature,
    };
    use contracts::{ArtifactSpec, Channel, UpdateManifest};
    use ed25519_dalek::{Signer, SigningKey};
    use sha2::Digest;

    fn manifest_and_key() -> (UpdateManifest, SigningKey) {
        let key = SigningKey::from_bytes(&[7_u8; 32]);
        let manifest = UpdateManifest {
            version: "1.2.3".to_string(),
            channel: Channel::Stable,
            min_supported_version: "1.0.0".to_string(),
            artifact: ArtifactSpec {
                url: "https://dl.example.com/app-1.2.3.tar.gz".to_string(),
                sha256_hex: String::new(),
                size_bytes: 0,
                target: "x86_64-unknown-linux-gnu".to_string(),
            },
            rollout: None,
            signature_hex: String::new(),
        };
        (manifest, key)
    }

    #[test]
    fn a_signed_manifest_verifies() {
        let (mut manifest, key) = manifest_and_key();
        let signature = key.sign(&canonical_payload(&manifest));
        manifest.signature_hex = hex::encode(signature.to_bytes());
        let verifying_key = key.verifying_key();
        assert!(verify_manifest_signature(&manifest, &verifying_key).is_ok());
    }

    #[test]
    fn a_tampered_manifest_fails_the_signature() {
        let (mut manifest, key) = manifest_and_key();
        let signature = key.sign(&canonical_payload(&manifest));
        manifest.signature_hex = hex::encode(signature.to_bytes());
        // The artifact URL is part of the signed payload.
        manifest.artifact.url = "https://evil.example.com/app.tar.gz".to_string();
        let verifying_key = key.verifying_key();
        assert_eq!(
            verify_manifest_signature(&manifest, &verifying_key),
            Err(UpdateVerifyError::InvalidSignature)
        );
    }

    #[test]
    fn a_signature_that_is_not_hex_is_refused() {
        let (mut manifest, key) = manifest_and_key();
        manifest.signature_hex = "not-hex".to_string();
        let verifying_key = key.verifying_key();
        assert_eq!(
            verify_manifest_signature(&manifest, &verifying_key),
            Err(UpdateVerifyError::InvalidSignatureHex)
        );
    }

    #[test]
    fn the_artifact_hash_and_size_are_checked() {
        let bytes = b"the artifact bytes";
        let digest = hex::encode(sha2::Sha256::digest(bytes));
        assert!(verify_artifact_bytes(bytes, &digest, bytes.len() as u64).is_ok());
        assert_eq!(
            verify_artifact_bytes(bytes, &digest, 999),
            Err(UpdateVerifyError::SizeMismatch)
        );
        assert_eq!(
            verify_artifact_bytes(bytes, &"00".repeat(32), bytes.len() as u64),
            Err(UpdateVerifyError::HashMismatch)
        );
    }

    #[test]
    fn a_downgrade_is_refused() {
        assert!(is_monotonic("1.2.3", "1.2.4"));
        assert!(!is_monotonic("1.2.3", "1.2.3"));
        assert!(!is_monotonic("1.2.3", "1.2.2"));
        assert!(!is_monotonic("not-a-version", "1.0.0"));
    }
}
