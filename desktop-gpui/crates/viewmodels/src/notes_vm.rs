//! The notes slice — the worked vertical slice of the kit.
//!
//! This is the portable twin of the notes slice the other kits ship: a
//! list surface with a status machine, an explicit command set and a port
//! the view-model declares and the adapter implements.
//!
//! The split is the whole point:
//!
//! - the **view-model** holds the state, names the commands and decides
//!   the status. It never renders, never calls HTTP and never touches the
//!   filesystem.
//! - the **port** ([`NotesPort`]) is declared here — by the consumer — and
//!   implemented by the adapter that can satisfy it.
//!
//! That is why this crate compiles and tests with no display, no GPU and
//! no platform dev libraries: it has no idea a window exists.

use contracts::{AppError, ErrorKind, UiStatus};

/// One note in the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    /// The note's id.
    pub id: String,
    /// The note's title.
    pub title: String,
    /// The note's body.
    pub body: String,
}

/// The port the notes view-model needs from the outside world.
///
/// A port is declared by its consumer and implemented by the adapter that
/// can satisfy it. The signature never grows an OS-specific parameter.
pub trait NotesPort {
    /// The notes to show.
    ///
    /// # Errors
    ///
    /// Returns the failure that maps onto a status.
    fn list(&self) -> Result<Vec<Note>, AppError>;
}

/// What the user can do on the notes surface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotesCommand {
    /// Load the notes.
    Refresh,
    /// Try again after a failure.
    Retry,
    /// Select a note.
    SelectItem(String),
}

/// The state the notes surface renders.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotesState {
    /// Where the slice is.
    pub status: UiStatus,
    /// The notes to render.
    pub notes: Vec<Note>,
    /// The selected note, when there is one.
    pub selected_id: Option<String>,
    /// The failure of the last load, when there was one.
    ///
    /// The status says what happened; this says why, for the banner.
    pub last_error: Option<AppError>,
}

/// The list view-model of the notes slice.
///
/// It holds the state, takes the commands and asks the port for the
/// data. It never renders and it never performs an effect itself.
#[derive(Debug, Clone)]
pub struct NotesViewModel {
    state: NotesState,
}

impl Default for NotesViewModel {
    fn default() -> Self {
        Self {
            state: NotesState {
                status: UiStatus::Loading,
                notes: Vec::new(),
                selected_id: None,
                last_error: None,
            },
        }
    }
}

impl NotesViewModel {
    /// A view-model in its initial state: loading, nothing loaded yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The state to render.
    #[must_use]
    pub fn state(&self) -> &NotesState {
        &self.state
    }

    /// The status to render.
    #[must_use]
    pub fn status(&self) -> &UiStatus {
        &self.state.status
    }

    /// The notes to render.
    #[must_use]
    pub fn notes(&self) -> &[Note] {
        &self.state.notes
    }

    /// Run a command.
    ///
    /// The load is synchronous here because the port is: the adapter
    /// behind a real port does its I/O on the tokio runtime and hands the
    /// result back. The view-model itself stays a pure state machine, so
    /// it stays testable without a runtime.
    pub fn dispatch(&mut self, command: NotesCommand, port: &dyn NotesPort) {
        match command {
            NotesCommand::Refresh | NotesCommand::Retry => self.load(port),
            NotesCommand::SelectItem(id) => self.select(&id),
        }
    }

    /// Load the notes and settle on a status.
    pub fn load(&mut self, port: &dyn NotesPort) {
        self.state.status = UiStatus::Loading;
        self.state.last_error = None;

        match port.list() {
            Ok(notes) => {
                self.state.status = if notes.is_empty() {
                    UiStatus::Empty
                } else {
                    UiStatus::Ready
                };
                self.state.notes = notes;
                // A selection that no longer exists is not a selection.
                if let Some(selected) = self.state.selected_id.clone()
                    && !self.state.notes.iter().any(|note| note.id == selected)
                {
                    self.state.selected_id = None;
                }
            }
            Err(error) => {
                self.state.notes.clear();
                self.state.selected_id = None;
                self.state.last_error = Some(error.clone());
                self.state.status = status_for(&error);
            }
        }
    }

    /// Select a note.
    ///
    /// Selecting a note that is not in the list is ignored: the list is
    /// the truth about what exists.
    pub fn select(&mut self, id: &str) {
        if self.state.notes.iter().any(|note| note.id == id) {
            self.state.selected_id = Some(id.to_string());
        }
    }
}

/// The status a failure maps onto.
///
/// The mapping lives in one place — the error mapper — and not at each
/// call site. A forbidden error becomes `Forbidden`, an offline condition
/// becomes `Offline`, a managed policy becomes `PolicyBlocked`, and
/// everything else becomes `Error`.
#[must_use]
pub fn status_for(error: &AppError) -> UiStatus {
    match error.kind {
        ErrorKind::Forbidden => UiStatus::Forbidden {
            required_permission: error.required_permission.clone(),
        },
        ErrorKind::NotFound => UiStatus::NotFound,
        ErrorKind::Offline | ErrorKind::Network => UiStatus::Offline,
        ErrorKind::Policy => UiStatus::PolicyBlocked {
            reason: error.message.clone(),
        },
        ErrorKind::Validation
        | ErrorKind::Auth
        | ErrorKind::Conflict
        | ErrorKind::RateLimited
        | ErrorKind::Server
        | ErrorKind::UpgradeRequired
        | ErrorKind::Internal => UiStatus::Error {
            code: error.kind.as_str().to_string(),
            message: error.message.clone(),
            correlation_id: error.correlation_id.clone(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::{Note, NotesCommand, NotesPort, NotesViewModel, status_for};
    use contracts::{AppError, ErrorKind, UiStatus};

    /// A port that answers with a canned result.
    struct FakePort {
        result: Result<Vec<Note>, AppError>,
    }

    impl NotesPort for FakePort {
        fn list(&self) -> Result<Vec<Note>, AppError> {
            self.result.clone()
        }
    }

    fn note(id: &str) -> Note {
        Note {
            id: id.to_string(),
            title: format!("Title {id}"),
            body: format!("Body {id}"),
        }
    }

    fn port_with(notes: Vec<Note>) -> FakePort {
        FakePort { result: Ok(notes) }
    }

    fn failing_port(error: AppError) -> FakePort {
        FakePort { result: Err(error) }
    }

    #[test]
    fn a_fresh_view_model_is_loading() {
        let vm = NotesViewModel::new();
        assert_eq!(vm.status(), &UiStatus::Loading);
        assert!(vm.notes().is_empty());
    }

    #[test]
    fn a_refresh_with_notes_settles_on_ready() {
        let mut vm = NotesViewModel::new();
        vm.dispatch(NotesCommand::Refresh, &port_with(vec![note("n-1")]));
        assert_eq!(vm.status(), &UiStatus::Ready);
        assert_eq!(vm.notes().len(), 1);
    }

    #[test]
    fn a_refresh_without_notes_settles_on_empty() {
        let mut vm = NotesViewModel::new();
        vm.dispatch(NotesCommand::Refresh, &port_with(vec![]));
        assert_eq!(vm.status(), &UiStatus::Empty);
        assert!(vm.notes().is_empty());
    }

    #[test]
    fn a_failure_settles_on_the_mapped_status() {
        let mut vm = NotesViewModel::new();
        vm.dispatch(
            NotesCommand::Refresh,
            &failing_port(AppError::forbidden("notes.read")),
        );
        assert_eq!(
            vm.status(),
            &UiStatus::Forbidden {
                required_permission: Some("notes.read".to_string()),
            }
        );
        assert!(vm.notes().is_empty());
        assert!(vm.state().last_error.is_some());
    }

    #[test]
    fn a_retry_after_a_failure_loads_again() {
        let mut vm = NotesViewModel::new();
        vm.dispatch(
            NotesCommand::Refresh,
            &failing_port(AppError::new(ErrorKind::Offline, "no network")),
        );
        assert_eq!(vm.status(), &UiStatus::Offline);
        vm.dispatch(NotesCommand::Retry, &port_with(vec![note("n-1")]));
        assert_eq!(vm.status(), &UiStatus::Ready);
        assert!(vm.state().last_error.is_none());
    }

    #[test]
    fn selecting_a_note_that_is_not_in_the_list_is_ignored() {
        let mut vm = NotesViewModel::new();
        vm.dispatch(NotesCommand::Refresh, &port_with(vec![note("n-1")]));
        vm.dispatch(
            NotesCommand::SelectItem("n-9".to_string()),
            &port_with(vec![]),
        );
        assert_eq!(vm.state().selected_id, None);
    }

    #[test]
    fn selecting_a_note_in_the_list_selects_it() {
        let mut vm = NotesViewModel::new();
        vm.dispatch(NotesCommand::Refresh, &port_with(vec![note("n-1")]));
        vm.dispatch(
            NotesCommand::SelectItem("n-1".to_string()),
            &port_with(vec![]),
        );
        assert_eq!(vm.state().selected_id.as_deref(), Some("n-1"));
    }

    #[test]
    fn a_refresh_drops_a_selection_that_is_gone() {
        let mut vm = NotesViewModel::new();
        vm.dispatch(NotesCommand::Refresh, &port_with(vec![note("n-1")]));
        vm.dispatch(
            NotesCommand::SelectItem("n-1".to_string()),
            &port_with(vec![]),
        );
        vm.dispatch(NotesCommand::Refresh, &port_with(vec![note("n-2")]));
        assert_eq!(vm.state().selected_id, None);
    }

    #[test]
    fn every_error_kind_maps_onto_a_status() {
        let cases = [
            (
                ErrorKind::Forbidden,
                UiStatus::Forbidden {
                    required_permission: None,
                },
            ),
            (ErrorKind::NotFound, UiStatus::NotFound),
            (ErrorKind::Offline, UiStatus::Offline),
            (ErrorKind::Network, UiStatus::Offline),
            (
                ErrorKind::Policy,
                UiStatus::PolicyBlocked {
                    reason: "boom".to_string(),
                },
            ),
            (
                ErrorKind::Server,
                UiStatus::Error {
                    code: "server".to_string(),
                    message: "boom".to_string(),
                    correlation_id: None,
                },
            ),
            (
                ErrorKind::Validation,
                UiStatus::Error {
                    code: "validation".to_string(),
                    message: "boom".to_string(),
                    correlation_id: None,
                },
            ),
        ];
        for (kind, expected) in cases {
            let error = AppError::new(kind, "boom");
            assert_eq!(status_for(&error), expected, "{kind} must map");
        }
    }
}
