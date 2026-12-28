---
id: DESKTOP_GPUI_PART4
version: 1.0.0
status: active
last_reviewed: 2026-12-05
review_cadence_days: 30
owner: desktop + security
depends_on: [DESKTOP_GPUI]
---

# PLAYBOOK_DESKTOP_GPUI_PART4-codex.md — PLAYBOOK_DESKTOP_GPUI-codex.md — Cross-platform GPU-accelerated Rust desktop application playbook using GPUI (Windows · Linux · macOS) (part 4)

<!-- Generated from PLAYBOOK_DESKTOP_GPUI_PART4.md by generate-playbooks-codex.py. -->

> **Codex CLI** · [Catalog](../README-codex.md) · [Shared source](../../PLAYBOOK_DESKTOP_GPUI_PART4.md)
>
> Use `codex-ollama` or `codex-openai`. Route `crates/**`, `platform/**`, `contracts/**`, `tests/**` through `$recon` and record the applicable checks in `$spec-verify`.

> Part 4 of 4. Main entry: [`PLAYBOOK_DESKTOP_GPUI-codex.md`](PLAYBOOK_DESKTOP_GPUI-codex.md). Covers: 23. Reference Appendices (Contracts, Sketches, CI & Support Matrix).

## 23. Reference Appendices (Contracts, Sketches, CI & Support Matrix)

### Appendix A — Root `Cargo.toml` Workspace Sketch

```toml
[workspace]
resolver = "2"
members = [
    "crates/app_contracts",
    "crates/sdk",
    "crates/core_domain",
    "crates/core_application",
    "crates/services",
    "crates/platform",
    "crates/ui_kit",
    "crates/gpui_app",
    "crates/xtask",
]

[workspace.package]
version = "1.0.0"
edition = "2024"
license = "Apache-2.0"

[workspace.dependencies]
anyhow = "1.0"
async-trait = "0.1"
chrono = { version = "0.4", features = ["serde"] }
directories = "5.0"
ed25519-dalek = { version = "2.1", features = ["rand_core"] }
futures = "0.3"
keyring = "3.2"
reqwest = { version = "0.12", default-features = false, features = ["json", "rustls-tls", "stream"] }
rusqlite = { version = "0.32", features = ["bundled"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
sha2 = "0.10"
thiserror = "2.0"
tokio = { version = "1.41", features = ["full"] }
tokio-tungstenite = "0.24"
tokio-util = { version = "0.7", features = ["rt"] }
tower = { version = "0.5", features = ["limit", "retry", "timeout", "util"] }
tracing = "0.1"
tracing-appender = "0.2"
tracing-subscriber = { version = "0.3", features = ["env-filter", "json"] }
url = "2.5"
uuid = { version = "1.11", features = ["v4", "serde"] }

[dev-dependencies]
insta = "1.41"
proptest = "1.5"
tempfile = "3.13"
wiremock = "0.6"
```

### Appendix B — `UiStatus` & ViewModel State Sketch (`crates/gpui_app/src/viewmodels/`)

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiStatus {
    Loading,
    Ready,
    Empty,
    Forbidden {
        required_permission: Option<String>,
    },
    NotFound,
    Offline,
    PolicyBlocked {
        reason: String,
    },
    Error {
        code: String,
        message: String,
        correlation_id: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeadRowVm {
    pub id: String,
    pub name: String,
    pub stage: String,
    pub pending_sync: bool,
}

#[derive(Debug, Clone)]
pub struct FunnelsViewModelState {
    pub status: UiStatus,
    pub leads: Vec<LeadRowVm>,
    pub selected_lead_id: Option<String>,
    pub is_realtime_connected: bool,
    pub outbox_pending_count: usize,
    pub last_error_banner: Option<String>,
}

impl Default for FunnelsViewModelState {
    fn default() -> Self {
        Self {
            status: UiStatus::Loading,
            leads: Vec::new(),
            selected_lead_id: None,
            is_realtime_connected: false,
            outbox_pending_count: 0,
            last_error_banner: None,
        }
    }
}
```

### Appendix C — Deep-Link & URL Allowlist Validator Sketch (`crates/app_contracts/src/routes.rs`)

```rust
use thiserror::Error;
use url::Url;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UserExperience {
    App,
    Admin,
    Partner,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeepLinkTarget {
    ProjectDetail { experience: UserExperience, project_id: String },
    LeadDetail { experience: UserExperience, lead_id: String },
    Settings { section: Option<String> },
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum DeepLinkError {
    #[error("invalid uri syntax")]
    InvalidUri,
    #[error("unsupported scheme")]
    UnsupportedScheme,
    #[error("route not allowed or malformed")]
    DisallowedRoute,
}

pub fn parse_deep_link(raw: &str, expected_scheme: &str) -> Result<DeepLinkTarget, DeepLinkError> {
    if raw.is_empty() || raw.len() > 2048 || raw.chars().any(|c| c.is_control()) {
        return Err(DeepLinkError::InvalidUri);
    }

    let parsed = Url::parse(raw).map_err(|_| DeepLinkError::InvalidUri)?;
    if parsed.scheme() != expected_scheme {
        return Err(DeepLinkError::UnsupportedScheme);
    }

    let segments: Vec<&str> = parsed
        .path_segments()
        .map(|s| s.filter(|seg| !seg.is_empty()).collect())
        .unwrap_or_default();

    match segments.as_slice() {
        ["app", "projects", project_id] if is_safe_id(project_id) => Ok(DeepLinkTarget::ProjectDetail {
            experience: UserExperience::App,
            project_id: (*project_id).to_string(),
        }),
        ["app", "funnels", "leads", lead_id] if is_safe_id(lead_id) => Ok(DeepLinkTarget::LeadDetail {
            experience: UserExperience::App,
            lead_id: (*lead_id).to_string(),
        }),
        ["admin", "projects", project_id] if is_safe_id(project_id) => Ok(DeepLinkTarget::ProjectDetail {
            experience: UserExperience::Admin,
            project_id: (*project_id).to_string(),
        }),
        ["settings"] => Ok(DeepLinkTarget::Settings { section: None }),
        ["settings", section] if is_safe_id(section) => Ok(DeepLinkTarget::Settings {
            section: Some((*section).to_string()),
        }),
        _ => Err(DeepLinkError::DisallowedRoute),
    }
}

fn is_safe_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}
```

### Appendix D — Policy Precedence & Lock Resolver Sketch (`crates/core_application/src/ports/policy.rs`)

```rust
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum PolicySource {
    Default,
    UserConfig,
    EnvOverride,
    ManagedPolicy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RealtimeMode {
    Auto,
    WebSocket,
    Sse,
    Polling,
    Off,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HardwareAccelerationMode {
    Auto,
    SoftwareOnly,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResolvedSetting<T> {
    pub value: T,
    pub source: PolicySource,
    pub locked: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EffectivePolicy {
    pub api_base_url: ResolvedSetting<String>,
    pub realtime_mode: ResolvedSetting<RealtimeMode>,
    pub hardware_acceleration: ResolvedSetting<HardwareAccelerationMode>,
    pub updates_enabled: ResolvedSetting<bool>,
    pub update_channel: ResolvedSetting<String>,
    pub kill_switch: ResolvedSetting<bool>,
    pub data_retention_days: ResolvedSetting<u32>,
    pub feature_flags: BTreeMap<String, bool>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct PartialPolicyLayer {
    pub api_base_url: Option<String>,
    pub realtime_mode: Option<RealtimeMode>,
    pub hardware_acceleration: Option<HardwareAccelerationMode>,
    pub updates_enabled: Option<bool>,
    pub update_channel: Option<String>,
    pub kill_switch: Option<bool>,
    pub data_retention_days: Option<u32>,
    pub feature_flags: Option<BTreeMap<String, bool>>,
}

pub fn resolve_policy(
    defaults: &PartialPolicyLayer,
    user: &PartialPolicyLayer,
    env: &PartialPolicyLayer,
    managed: &PartialPolicyLayer,
) -> EffectivePolicy {
    let api_base_url = pick_setting(
        defaults.api_base_url.clone().unwrap_or_else(|| "https://api.example.com".to_string()),
        user.api_base_url.clone(),
        env.api_base_url.clone(),
        managed.api_base_url.clone(),
    );

    let realtime_mode = pick_setting(
        defaults.realtime_mode.unwrap_or(RealtimeMode::Auto),
        user.realtime_mode,
        env.realtime_mode,
        managed.realtime_mode,
    );

    let hardware_acceleration = pick_setting(
        defaults.hardware_acceleration.unwrap_or(HardwareAccelerationMode::Auto),
        user.hardware_acceleration,
        env.hardware_acceleration,
        managed.hardware_acceleration,
    );

    let updates_enabled = pick_setting(
        defaults.updates_enabled.unwrap_or(true),
        user.updates_enabled,
        env.updates_enabled,
        managed.updates_enabled,
    );

    let update_channel = pick_setting(
        defaults.update_channel.clone().unwrap_or_else(|| "stable".to_string()),
        user.update_channel.clone(),
        env.update_channel.clone(),
        managed.update_channel.clone(),
    );

    let kill_switch = pick_setting(
        defaults.kill_switch.unwrap_or(false),
        user.kill_switch,
        env.kill_switch,
        managed.kill_switch,
    );

    let data_retention_days = pick_setting(
        defaults.data_retention_days.unwrap_or(30),
        user.data_retention_days,
        env.data_retention_days,
        managed.data_retention_days,
    );

    let mut feature_flags = BTreeMap::new();
    for layer in [
        defaults.feature_flags.as_ref(),
        user.feature_flags.as_ref(),
        env.feature_flags.as_ref(),
        managed.feature_flags.as_ref(),
    ]
    .into_iter()
    .flatten()
    {
        for (k, v) in layer {
            feature_flags.insert(k.clone(), *v);
        }
    }

    EffectivePolicy {
        api_base_url,
        realtime_mode,
        hardware_acceleration,
        updates_enabled,
        update_channel,
        kill_switch,
        data_retention_days,
        feature_flags,
    }
}

fn pick_setting<T>(
    default_val: T,
    user_val: Option<T>,
    env_val: Option<T>,
    managed_val: Option<T>,
) -> ResolvedSetting<T> {
    if let Some(v) = managed_val {
        return ResolvedSetting {
            value: v,
            source: PolicySource::ManagedPolicy,
            locked: true,
        };
    }
    if let Some(v) = env_val {
        return ResolvedSetting {
            value: v,
            source: PolicySource::EnvOverride,
            locked: false,
        };
    }
    if let Some(v) = user_val {
        return ResolvedSetting {
            value: v,
            source: PolicySource::UserConfig,
            locked: false,
        };
    }
    ResolvedSetting {
        value: default_val,
        source: PolicySource::Default,
        locked: false,
    }
}
```

### Appendix E — Ed25519 Update Manifest Verification Sketch (`crates/services/src/updater_service.rs`)

```rust
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SignedUpdateManifest {
    pub version: String,
    pub channel: String,
    pub min_supported_version: String,
    pub artifact_url: String,
    pub artifact_sha256_hex: String,
    pub artifact_size_bytes: u64,
    pub signature_hex: String,
}

#[derive(Debug, Error)]
pub enum UpdateVerifyError {
    #[error("invalid signature hex")]
    InvalidSignatureHex,
    #[error("signature verification failed")]
    InvalidSignature,
    #[error("artifact digest mismatch")]
    HashMismatch,
    #[error("artifact size mismatch")]
    SizeMismatch,
}

pub fn verify_manifest_signature(
    manifest: &SignedUpdateManifest,
    verifying_key: &VerifyingKey,
) -> Result<(), UpdateVerifyError> {
    let sig_bytes = hex::decode(&manifest.signature_hex).map_err(|_| UpdateVerifyError::InvalidSignatureHex)?;
    let signature = Signature::from_slice(&sig_bytes).map_err(|_| UpdateVerifyError::InvalidSignatureHex)?;

    let canonical_payload = serde_json::to_vec(&(
        &manifest.version,
        &manifest.channel,
        &manifest.min_supported_version,
        &manifest.artifact_url,
        &manifest.artifact_sha256_hex,
        manifest.artifact_size_bytes,
    ))
    .map_err(|_| UpdateVerifyError::InvalidSignatureHex)?;

    verifying_key
        .verify(&canonical_payload, &signature)
        .map_err(|_| UpdateVerifyError::InvalidSignature)
}

pub fn verify_artifact_bytes(
    bytes: &[u8],
    expected_sha256_hex: &str,
    expected_size_bytes: u64,
) -> Result<(), UpdateVerifyError> {
    if bytes.len() as u64 != expected_size_bytes {
        return Err(UpdateVerifyError::SizeMismatch);
    }
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let actual_hex = hex::encode(hasher.finalize());
    if !actual_hex.eq_ignore_ascii_case(expected_sha256_hex) {
        return Err(UpdateVerifyError::HashMismatch);
    }
    Ok(())
}
```

### Appendix F — Cross-OS CI Workflow Sketch (`.github/workflows/cross-os-build.yml`)

```yaml
name: Cross-OS Build

on:
  pull_request:
    branches: [main]
  push:
    branches: [main]

jobs:
  build:
    fail-fast: false
    strategy:
      matrix:
        include:
          - os: ubuntu-24.04
            target: x86_64-unknown-linux-gnu
            artifact_name: myapp-desktop-linux-x64
          - os: ubuntu-24.04-arm
            target: aarch64-unknown-linux-gnu
            artifact_name: myapp-desktop-linux-arm64
          - os: macos-14
            target: aarch64-apple-darwin
            artifact_name: myapp-desktop-macos-arm64
          - os: macos-13
            target: x86_64-apple-darwin
            artifact_name: myapp-desktop-macos-x64
          - os: windows-2022
            target: x86_64-pc-windows-msvc
            artifact_name: myapp-desktop-windows-x64
          - os: windows-11-arm
            target: aarch64-pc-windows-msvc
            artifact_name: myapp-desktop-windows-arm64

    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          targets: ${{ matrix.target }}
          components: rustfmt, clippy
      - uses: Swatinem/rust-cache@v2
        with:
          key: ${{ matrix.os }}-${{ matrix.target }}
      - name: Build release binary
        run: cargo build --locked --release -p gpui_app --target ${{ matrix.target }}
      - name: Run unit & contract tests
        run: cargo test --locked --workspace --lib
```

### Appendix G — Support Matrix Template (`docs/support-matrix.md`)

| Target OS | Architectures | Display / Graphics Notes | Packaging & Fleet Management | Support Status |
|---|---|---|---|---|
| **Windows 10 (22H2+) / Windows 11** | `x86_64`, `aarch64` | Win32 windowing, GPU acceleration + `--disable-gpu` / safe mode fallback | `.msi` (Intune/GPO/SCCM), signed `.zip`, Winget/Scoop | Supported (verify GPUI build per release) |
| **macOS 13+** | `aarch64`, `x86_64` | Cocoa windowing, Metal rendering; Apple Developer ID signing + notarization | `.dmg`, `.pkg` (MDM), signed `.zip`, Homebrew | Supported (verify GPUI build per release) |
| **Linux (Ubuntu LTS / Debian / Fedora)** | `x86_64`, `aarch64` | X11 and Wayland sessions; Vulkan/wgpu/Blade & `font-kit` dependencies; software fallback | `.deb`, `.rpm`, `.AppImage`, `.flatpak`, `.tar.gz` | Supported (verify distro & Wayland/X11 per release) |
