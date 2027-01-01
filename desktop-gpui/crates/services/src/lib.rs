//! services — the outbound adapters of the `<app>` desktop app.
//!
//! The SDK client, the OIDC flows, the OS keyring store, the `SQLite`
//! store, the file lock, the realtime transports, the policy loader, the
//! updater and the telemetry subscriber.
//!
//! The layer rule (`PLAYBOOK_DESKTOP_GPUI.md` section 5.2): the
//! services layer owns every **effect**. It depends on `contracts` and
//! `core` — **never on gpui**. A service has no business knowing that
//! a window exists.
//!
//! Every rule that is not a socket lives here, not in the transport: the
//! host allowlist, the retry policy, the error mapping, the backoff
//! bounds, the redaction. The socket is the smallest possible part.

#![forbid(unsafe_code)]

pub mod auth_oidc;
pub mod fs_lock;
pub mod keyring_store;
pub mod policy_loader;
pub mod realtime;
pub mod realtime_poll;
pub mod realtime_sse;
pub mod realtime_ws;
pub mod sdk_adapter;
pub mod sqlite_store;
pub mod telemetry_service;
pub mod updater_service;

pub use auth_oidc::{DeviceCodeFlow, DeviceCodeState, PkcePair, PkceState, RefreshCoordinator};
pub use fs_lock::{InstanceLock, LockState};
pub use keyring_store::{KeyringCapability, KeyringStore};
pub use policy_loader::{LayerSource, PolicyLayers, PolicyLoader};
pub use realtime::{Backoff, TransportState};
pub use realtime_poll::{PollInterval, PollState};
pub use sdk_adapter::{HostAllowlist, RequestHeaders, RetryPolicy, map_status};
pub use sqlite_store::{SCHEMA_VERSION, SqliteStore, StoreStatus};
pub use telemetry_service::{Event, Redactor};
pub use updater_service::{
    UpdateVerifyError, canonical_payload, is_monotonic, verify_artifact_bytes,
    verify_manifest_signature,
};
