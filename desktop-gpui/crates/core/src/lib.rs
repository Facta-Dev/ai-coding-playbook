//! core — the pure domain layer of the `<app>` desktop app.
//!
//! Strongly typed ids, the session, the funnel and stage rules, the
//! project invariants, the outbox and the domain events. The world arrives
//! as data and leaves as data.
//!
//! The layer rule (`PLAYBOOK_DESKTOP_GPUI.md` section 5.2): no gpui, no
//! HTTP, no SQL, no OS crate, no filesystem, no environment, no process.
//! The architecture test in `crates/contracts/tests/architecture.rs`
//! asserts that none of those leak in.
//!
//! The core never reads a clock and never opens a socket: the caller
//! supplies the timestamp and the effect leaves through a port.

#![forbid(unsafe_code)]

// A workspace package named `core` shadows the standard library's `core`
// crate in the extern prelude of every dependent: `::core::fmt` (which
// `thiserror` expands to) and `::core::prelude::v1::test` (which
// `#[tokio::test]` expands to) would resolve to THIS crate instead of the
// standard library, and every dependent of `core` would fail to compile.
//
// Re-exporting the standard library's `core` keeps those macro expansions
// resolving correctly, so the crate name stays literal (`core`) as the kit
// documents it and no dependent needs a rename.
//
// ponytail: the alternative is renaming the crate to `domain` and
// rewriting every mention of it across the kit's docs, manifests and
// tests; this shim is one line and keeps the name the kit promises.
#[doc(hidden)]
#[allow(clippy::wildcard_imports)]
pub use ::core::*;

pub mod events;
pub mod funnel;
pub mod ids;
pub mod outbox;
pub mod project;
pub mod session;

pub use events::DomainEvent;
pub use funnel::{Funnel, Lead, Stage, TransitionError};
pub use ids::{IdError, LeadId, ProjectId, TenantId, UserId};
pub use outbox::{ChangeKind, Outbox, OutboxEntry, OutboxError};
pub use project::{Campaign, CampaignStatus, Project, ProjectError, ProjectStatus};
pub use session::{ActiveRole, AuthState, Session, UserProfile};
