//! `ui_kit` — the shared GPUI widgets, design tokens and status renderer.
//!
//! THE FEATURE GATE LIVES HERE (ADR-0002): `gpui` is an optional
//! dependency behind the non-default `ui` feature, so the default
//! dependency graph contains no GPUI at all and the default gate runs on a
//! headless, GPU-less CI runner.
//!
//! Without the `ui` feature this crate compiles to a small portable tree:
//! the [`UiStatus`] contract, the view-model state and the design tokens.
//! The GPUI half — the theme, the status renderer and the re-exported
//! `gpui` crate — appears only when the feature is on.
//!
//! The status contract itself lives in `crates/contracts`, the one crate
//! every layer may depend on: the headless view-models produce the
//! status, this crate renders it, and `ui_status` re-exports the canonical
//! types. `ui_kit::UiStatus` and `contracts::UiStatus` are the SAME type,
//! not a look-alike — a second definition would be a second source of
//! truth for the eight states, and the two would drift.

#![forbid(unsafe_code)]
#![cfg_attr(not(feature = "ui"), allow(dead_code))]

// The portable half: the presentation contract every view honours, the
// view-model state, and the design tokens.
pub mod tokens;
pub mod ui_status;

pub use ui_status::{Row, UiStatus, ViewModelState};

// The GPUI half.
#[cfg(feature = "ui")]
pub mod status_view;
#[cfg(feature = "ui")]
pub mod theme;

#[cfg(feature = "ui")]
pub use status_view::StatusView;
#[cfg(feature = "ui")]
pub use theme::Theme;

/// The GPUI crate, re-exported.
///
/// The workspace declares `gpui` as a NON-optional dependency (cargo
/// rejects an optional workspace dependency) and only `crates/ui_kit`
/// marks it optional, so `crates/gpui_app` cannot depend on it
/// directly. Re-exporting it here gives the app crate the `gpui::` paths
/// — and the `gpui::` paths inside GPUI's own macro expansions — without
/// a second dependency edge.
#[cfg(feature = "ui")]
pub use gpui;
