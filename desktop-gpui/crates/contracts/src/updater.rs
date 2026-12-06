//! The update manifest — the shape the release channel publishes.
//!
//! The manifest is signed. The client verifies in this order and stops at
//! the first failure:
//!
//! 1. the **signature** over the manifest's canonical bytes,
//! 2. the **hash** (SHA-256) over the downloaded artifact,
//! 3. the **monotonicity** of the version against the running one.
//!
//! This module owns the *shapes*; the verification lives in the services
//! layer, because verifying a signature is an effect.

use serde::{Deserialize, Serialize};

/// The release channel a client follows.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Channel {
    /// The stable channel.
    Stable,
    /// The beta channel.
    Beta,
    /// The nightly channel.
    Nightly,
    /// A channel named by the operator's policy.
    Custom(String),
}

impl std::fmt::Display for Channel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Channel {
    /// The wire spelling of the channel.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Stable => "stable",
            Self::Beta => "beta",
            Self::Nightly => "nightly",
            Self::Custom(name) => name,
        }
    }

    /// Parse a wire spelling back into the channel.
    /// Parse a wire spelling back.
    ///
    /// An unknown spelling returns `None`: a newer producer may send a
    /// value this build does not know, and that is a version difference,
    /// not an error.
    #[must_use]
    pub fn parse(channel: &str) -> Option<Self> {
        match channel {
            "stable" => Some(Self::Stable),
            "beta" => Some(Self::Beta),
            "nightly" => Some(Self::Nightly),
            other if !other.is_empty() => Some(Self::Custom(other.to_string())),
            _ => None,
        }
    }
}

/// One downloadable artifact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactSpec {
    /// The download URL.
    pub url: String,
    /// The SHA-256 of the artifact, lowercase hex.
    pub sha256_hex: String,
    /// The artifact size in bytes.
    pub size_bytes: u64,
    /// The target triple the artifact is built for.
    pub target: String,
}

/// How widely a release is rolled out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RolloutSpec {
    /// The percentage of clients that receive the release (0-100).
    pub percentage: u8,
    /// The Unix timestamp the rollout starts at.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub starts_at: Option<i64>,
}

impl RolloutSpec {
    /// A rollout covering every client.
    #[must_use]
    pub fn everyone() -> Self {
        Self {
            percentage: 100,
            starts_at: None,
        }
    }

    /// Whether the rollout covers the given client.
    ///
    /// The bucket is derived from a stable per-installation id, so the same
    /// client keeps the same answer across restarts — a rollout that
    /// reshuffles on every launch is a rollout nobody can debug.
    #[must_use]
    pub fn covers(&self, installation_id: &str) -> bool {
        if self.percentage >= 100 {
            return true;
        }
        if self.percentage == 0 {
            return false;
        }
        bucket_of(installation_id) < u32::from(self.percentage)
    }
}

/// The bucket a client falls into: 0-99, stable per installation.
fn bucket_of(installation_id: &str) -> u32 {
    // FNV-1a: a stable, dependency-free hash. The exact function does
    // not matter — only that it is stable and spreads evenly.
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in installation_id.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    (hash % 100) as u32
}

/// The signed manifest of a release.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateManifest {
    /// The release version.
    pub version: String,
    /// The channel the release belongs to.
    pub channel: Channel,
    /// The oldest version that may still talk to the server.
    ///
    /// A client below this version is refused the update and told to
    /// upgrade by other means.
    pub min_supported_version: String,
    /// The artifact to download.
    pub artifact: ArtifactSpec,
    /// The rollout spec.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rollout: Option<RolloutSpec>,
    /// The Ed25519 signature over the canonical payload, lowercase hex.
    pub signature_hex: String,
}

impl UpdateManifest {
    /// The bytes the signature covers.
    ///
    /// The canonical payload is the tuple of the signed fields in a fixed
    /// order. The signature is over **these bytes**, not over the JSON
    /// text: a JSON encoder that reorders or re-spaces the fields would
    /// otherwise break the signature.
    #[must_use]
    pub fn canonical_payload(&self) -> Vec<u8> {
        // A tuple serializes as a JSON array with a fixed field order.
        serde_json::to_vec(&(
            &self.version,
            &self.channel,
            &self.min_supported_version,
            &self.artifact.url,
            &self.artifact.sha256_hex,
            self.artifact.size_bytes,
        ))
        .unwrap_or_default()
    }
}

/// A semantic version, as the update channel publishes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    /// The major component.
    pub major: u64,
    /// The minor component.
    pub minor: u64,
    /// The patch component.
    pub patch: u64,
}

impl Version {
    /// Parse a `major.minor.patch` version.
    ///
    /// A pre-release suffix (`1.2.3-beta.1`) is refused: the update
    /// channel publishes plain versions, and a version that cannot be
    /// compared is a version that cannot be checked for monotonicity.
    #[must_use]
    pub fn parse(version: &str) -> Option<Self> {
        let mut parts = version.split('.');
        let major = parts.next()?.parse().ok()?;
        let minor = parts.next()?.parse().ok()?;
        let patch = parts.next()?.parse().ok()?;
        if parts.next().is_some() {
            return None;
        }
        Some(Self {
            major,
            minor,
            patch,
        })
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

#[cfg(test)]
mod tests {
    use super::{ArtifactSpec, Channel, RolloutSpec, UpdateManifest, Version};

    fn manifest() -> UpdateManifest {
        UpdateManifest {
            version: "1.2.3".to_string(),
            channel: Channel::Stable,
            min_supported_version: "1.0.0".to_string(),
            artifact: ArtifactSpec {
                url: "https://dl.example.com/app-1.2.3.tar.gz".to_string(),
                sha256_hex: "ab".repeat(32),
                size_bytes: 1024,
                target: "x86_64-unknown-linux-gnu".to_string(),
            },
            rollout: Some(RolloutSpec::everyone()),
            signature_hex: "cd".repeat(64),
        }
    }

    #[test]
    fn the_channel_spelling_round_trips() {
        assert_eq!(Channel::parse("stable"), Some(Channel::Stable));
        assert_eq!(Channel::parse("beta"), Some(Channel::Beta));
        assert_eq!(Channel::parse("nightly"), Some(Channel::Nightly));
        assert_eq!(
            Channel::parse("corp"),
            Some(Channel::Custom("corp".to_string()))
        );
        assert_eq!(Channel::parse(""), None);
    }

    #[test]
    fn the_canonical_payload_is_stable_across_encodings() {
        let first = manifest().canonical_payload();
        let second = manifest().canonical_payload();
        assert_eq!(first, second);
        assert!(first.starts_with(b"[\"1.2.3\""), "{first:?}");
    }

    #[test]
    fn the_manifest_round_trips_through_json() {
        let text = serde_json::to_string(&manifest()).expect("serialize");
        let back: UpdateManifest = serde_json::from_str(&text).expect("deserialize");
        assert_eq!(back, manifest());
    }

    #[test]
    fn a_full_rollout_covers_everyone_and_a_zero_rollout_covers_nobody() {
        assert!(RolloutSpec::everyone().covers("installation-1"));
        let none = RolloutSpec {
            percentage: 0,
            starts_at: None,
        };
        assert!(!none.covers("installation-1"));
    }

    #[test]
    fn a_partial_rollout_is_stable_per_installation() {
        let rollout = RolloutSpec {
            percentage: 50,
            starts_at: None,
        };
        let first = rollout.covers("installation-1");
        assert_eq!(first, rollout.covers("installation-1"));
    }

    #[test]
    fn the_version_parses_and_compares() {
        let version = Version::parse("1.2.3").expect("valid version");
        assert_eq!(version.to_string(), "1.2.3");
        assert!(Version::parse("1.2.3").expect("valid") > Version::parse("1.2.2").expect("valid"));
        assert!(Version::parse("1.10.0").expect("valid") > Version::parse("1.9.0").expect("valid"));
    }

    #[test]
    fn an_unparsable_version_is_refused() {
        assert!(Version::parse("1.2").is_none());
        assert!(Version::parse("1.2.3-beta").is_none());
        assert!(Version::parse("x.y.z").is_none());
    }
}
