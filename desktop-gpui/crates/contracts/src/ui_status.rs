//! The `UiStatus` enum — the portable presentation contract.
//!
//! This is the reason the default gate can prove the presentation
//! contract with NO display, NO GPU and NO platform dev libraries: the
//! enum carries no `gpui` import, so it compiles and tests in the
//! portable feature set.
//!
//! The enum lives in `contracts` because it is the ONE crate every layer
//! may depend on: the headless view-models produce it, the GPUI views
//! render it, and the widget crate re-exports it. A second definition
//! would be a second source of truth for the eight states, and the two
//! would drift.
//!
//! Every state a view can be in is listed here, and every state carries
//! the detail a user needs to act on it. A view-model that cannot
//! express its state here cannot express it at all.

use serde::{Deserialize, Serialize};

/// The state a screen or a widget is in.
///
/// A screen is never "loading with an error" or "empty but forbidden" —
/// those are separate states, and each one has its own rendering, its own
/// retry affordance and its own accessibility announcement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiStatus {
    /// A request is in flight and there is nothing to show yet.
    Loading,
    /// The request succeeded and there is data to render.
    Ready,
    /// The request succeeded and there is no data. Not an error: an empty
    /// list is a first-class outcome with its own empty state.
    Empty,
    /// The user lacks the permission the surface needs. The server
    /// authorizes; the client may hide or disable the control, but it
    /// never grants.
    Forbidden {
        /// The permission the surface needs, when the server named one.
        required_permission: Option<String>,
    },
    /// The requested entity does not exist.
    NotFound,
    /// The client is offline and the cached state is stale.
    Offline,
    /// A managed policy forbids the action. Distinct from `Forbidden`:
    /// this is the operator's policy, not the user's permission, and the
    /// message differs.
    PolicyBlocked {
        /// Why the policy forbids the action.
        reason: String,
    },
    /// The request failed. The retry affordance belongs here.
    Error {
        /// The stable, machine-readable error code.
        code: String,
        /// The human-readable error message.
        message: String,
        /// The correlation id that ties the failure to the server log.
        correlation_id: Option<String>,
    },
}

impl UiStatus {
    /// Whether the surface is waiting for data.
    ///
    /// A surface in this state shows a spinner and disables its actions.
    #[must_use]
    pub const fn is_loading(&self) -> bool {
        matches!(self, Self::Loading)
    }

    /// Whether the surface has settled on a terminal state.
    ///
    /// Every non-loading state is terminal: it either has content to show
    /// or a reason why it does not.
    #[must_use]
    pub const fn is_settled(&self) -> bool {
        !self.is_loading()
    }

    /// Whether the surface shows an error the user can act on.
    ///
    /// `Offline` and `Error` offer a retry; `Forbidden`,
    /// `PolicyBlocked` and `NotFound` do not.
    #[must_use]
    pub const fn is_retryable(&self) -> bool {
        matches!(self, Self::Offline | Self::Error { .. })
    }

    /// Whether the surface has no content to render.
    ///
    /// `Empty` is the only state where "no rows" is the correct outcome
    /// rather than a failure.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        matches!(self, Self::Empty)
    }

    /// The label a screen shows for this state.
    ///
    /// The message is part of the contract, not of the view: two screens
    /// in the same state must say the same thing.
    #[must_use]
    pub fn label(&self) -> String {
        match self {
            Self::Loading => "Loading…".to_string(),
            Self::Ready => "Ready".to_string(),
            Self::Empty => "Nothing to show yet".to_string(),
            Self::Forbidden { .. } => "You do not have access to this".to_string(),
            Self::NotFound => "Not found".to_string(),
            Self::Offline => "Offline — showing the last known data".to_string(),
            Self::PolicyBlocked { reason } => format!("Blocked by policy: {reason}"),
            Self::Error { message, .. } => message.clone(),
        }
    }
}

/// One row of a list surface.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Row {
    /// The stable identifier of the row.
    pub id: String,
    /// The primary label of the row.
    pub title: String,
    /// The secondary label of the row.
    pub subtitle: Option<String>,
    /// Whether the row has a pending local change that has not synced.
    pub pending_sync: bool,
}

/// The read-only state a list surface renders.
///
/// This is the "typed state data" half of the `ViewModel` contract
/// (`PLAYBOOK_DESKTOP_GPUI.md` section 5.3): the view reads it and
/// renders it, and it never computes anything.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ViewModelState {
    /// The state of the surface.
    pub status: UiStatus,
    /// The rows the surface renders.
    pub rows: Vec<Row>,
    /// The identifier of the selected row.
    pub selected_id: Option<String>,
    /// How many rows have a pending local change.
    pub pending_sync: usize,
    /// The banner the surface shows above the rows.
    pub banner: Option<String>,
}

impl Default for ViewModelState {
    fn default() -> Self {
        Self {
            status: UiStatus::Loading,
            rows: Vec::new(),
            selected_id: None,
            pending_sync: 0,
            banner: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Row, UiStatus, ViewModelState};

    fn error() -> UiStatus {
        UiStatus::Error {
            code: "E_BACKEND".to_string(),
            message: "The service is unavailable".to_string(),
            correlation_id: Some("cid-1".to_string()),
        }
    }

    #[test]
    fn loading_is_the_default_and_is_not_settled() {
        assert_eq!(ViewModelState::default().status, UiStatus::Loading);
        assert!(UiStatus::Loading.is_loading());
        assert!(!UiStatus::Loading.is_settled());
    }

    #[test]
    fn every_other_state_is_settled() {
        for status in [
            UiStatus::Ready,
            UiStatus::Empty,
            UiStatus::Forbidden {
                required_permission: None,
            },
            UiStatus::NotFound,
            UiStatus::Offline,
            UiStatus::PolicyBlocked {
                reason: "no downloads".to_string(),
            },
            error(),
        ] {
            assert!(status.is_settled(), "{status:?} must be settled");
            assert!(!status.is_loading(), "{status:?} must not be loading");
        }
    }

    #[test]
    fn only_offline_and_error_offer_a_retry() {
        assert!(UiStatus::Offline.is_retryable());
        assert!(error().is_retryable());
        for status in [
            UiStatus::Loading,
            UiStatus::Ready,
            UiStatus::Empty,
            UiStatus::Forbidden {
                required_permission: None,
            },
            UiStatus::NotFound,
            UiStatus::PolicyBlocked {
                reason: "no downloads".to_string(),
            },
        ] {
            assert!(!status.is_retryable(), "{status:?} must not be retryable");
        }
    }

    #[test]
    fn only_empty_is_the_empty_state() {
        assert!(UiStatus::Empty.is_empty());
        for status in [
            UiStatus::Loading,
            UiStatus::Ready,
            UiStatus::Forbidden {
                required_permission: None,
            },
            UiStatus::NotFound,
            UiStatus::Offline,
            UiStatus::Error {
                code: "E".to_string(),
                message: "boom".to_string(),
                correlation_id: None,
            },
            UiStatus::PolicyBlocked {
                reason: "no downloads".to_string(),
            },
        ] {
            assert!(!status.is_empty(), "{status:?} must not be the empty state");
        }
    }

    #[test]
    fn every_state_has_a_label() {
        for status in [
            UiStatus::Loading,
            UiStatus::Ready,
            UiStatus::Empty,
            UiStatus::Forbidden {
                required_permission: None,
            },
            UiStatus::NotFound,
            UiStatus::Offline,
            UiStatus::PolicyBlocked {
                reason: "no downloads".to_string(),
            },
            error(),
        ] {
            assert!(!status.label().is_empty());
        }
    }

    #[test]
    fn the_state_data_round_trips_through_json() {
        let state = ViewModelState {
            status: error(),
            rows: vec![Row {
                id: "r-1".to_string(),
                title: "Title".to_string(),
                subtitle: None,
                pending_sync: true,
            }],
            selected_id: Some("r-1".to_string()),
            pending_sync: 1,
            banner: Some("Offline".to_string()),
        };
        let text = serde_json::to_string(&state).expect("serialize");
        let back: ViewModelState = serde_json::from_str(&text).expect("deserialize");
        assert_eq!(back, state);
    }
}
