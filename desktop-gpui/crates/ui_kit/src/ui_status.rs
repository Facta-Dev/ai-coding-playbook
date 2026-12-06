//! The `UiStatus` enum — the portable presentation contract.
//!
//! This file is the reason the default gate can prove the presentation
//! contract with NO display, NO GPU and NO platform dev libraries: it
//! carries no `gpui` import, so it compiles and tests in the portable
//! feature set. The GPUI views render these states; they never invent
//! them.
//!
//! The enum itself lives in `crates/contracts/src/ui_status.rs`, because
//! that is the ONE crate every layer may depend on: the headless
//! view-models produce the status, this crate renders it, and the
//! application crate wires the two together. A second definition would
//! be a second source of truth for the eight states, and the two would
//! drift.
//!
//! This module re-exports the canonical types, so `ui_kit::UiStatus` is
//! the same type as `contracts::UiStatus` — not a look-alike.

/// The state a screen or a widget is in.
pub use contracts::ui_status::UiStatus;

/// One row of a list surface.
pub use contracts::ui_status::Row;

/// The read-only state a list surface renders.
pub use contracts::ui_status::ViewModelState;
