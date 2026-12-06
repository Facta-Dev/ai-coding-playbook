//! contracts — the versioned public surface of the `<app>` desktop app.
//!
//! Everything that crosses a boundary lives here: the error taxonomy, the
//! permission catalog, the route grammar and the deep-link parser, the
//! realtime envelope, the managed-policy model and the update manifest.
//!
//! The layer rule (`PLAYBOOK_DESKTOP_GPUI.md` section 5.2): this crate
//! depends inward on NOTHING — no internal crate, no gpui, no HTTP, no fs,
//! no OS crate. A change to any shape in here is a breaking contract
//! change.
//!
//! The rule is enforced, not documented: the architecture test in
//! `crates/contracts/tests/architecture.rs` fails if a forbidden import
//! ever lands here.

#![forbid(unsafe_code)]

pub mod errors;
pub mod permissions;
pub mod policy;
pub mod realtime;
pub mod routes;
pub mod ui_status;
pub mod updater;

pub use errors::{AppError, ErrorKind};
pub use permissions::{Permission, PermissionError, PermissionSet};
pub use policy::{
    EffectivePolicy, HardwareAccelerationMode, ManagedPolicy, PartialPolicyLayer, PolicySource,
    RealtimeMode, ResolvedSetting, resolve_policy,
};
pub use realtime::{EventKind, GapAction, RealtimeEnvelope, ResumeCursor};
pub use routes::{DeepLinkError, DeepLinkTarget, Route, UserExperience, parse_deep_link};
pub use ui_status::{Row, UiStatus, ViewModelState};
pub use updater::{ArtifactSpec, Channel, RolloutSpec, UpdateManifest, Version};
