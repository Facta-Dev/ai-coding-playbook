//! The view-model layer.
//!
//! A view-model holds state and takes commands. It never renders and it
//! never calls HTTP, SQL or the operating system directly — that is the
//! application layer's job (`PLAYBOOK_DESKTOP_GPUI.md` §5.3).
//!
//! Every screen owns one of these, and the view renders exactly what it
//! says. The status is explicit: a view-model that cannot express its
//! state cannot express it at all.

use ui_kit::{Row, UiStatus, ViewModelState};

/// The state of the application shell.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct ShellViewModel {
    /// The title of the current screen.
    pub(crate) title: String,
    /// The state of the current screen.
    pub(crate) state: ViewModelState,
}

/// The commands the shell accepts.
///
/// The views dispatch these; the shell decides what they mean. A view
/// never reaches into the state and mutates it — that is how a view ends
/// up with business rules in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ShellCommand {
    /// Reload the current screen.
    Refresh,
    /// Retry after an error or an offline state.
    Retry,
    /// Select the row with this id.
    Select(String),
    /// Move the selection to the next row.
    SelectNext,
    /// Move the selection to the previous row.
    SelectPrevious,
    /// Dismiss the banner.
    DismissBanner,
}

impl ShellViewModel {
    /// Creates a shell view-model for a screen in the `Loading` state.
    pub(crate) fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            state: ViewModelState::default(),
        }
    }

    /// The status of the current screen.
    pub(crate) fn status(&self) -> &UiStatus {
        &self.state.status
    }

    /// Applies a command to the view-model.
    ///
    /// The view-model owns the rules: a `Refresh` moves the screen to
    /// `Loading`, a `Retry` does the same but only when a retry can
    /// actually help.
    pub(crate) fn apply(&mut self, command: ShellCommand) {
        match command {
            ShellCommand::Refresh => {
                self.state.status = UiStatus::Loading;
                self.state.banner = None;
            }
            ShellCommand::Retry => {
                if self.state.status.is_retryable() {
                    self.state.status = UiStatus::Loading;
                    self.state.banner = None;
                }
            }
            ShellCommand::Select(id) => {
                if self.state.rows.iter().any(|row| row.id == id) {
                    self.state.selected_id = Some(id);
                }
            }
            ShellCommand::SelectNext => self.select_offset(1),
            ShellCommand::SelectPrevious => self.select_offset(-1),
            ShellCommand::DismissBanner => {
                self.state.banner = None;
            }
        }
    }

    /// Replaces the rows of the screen and settles the status.
    ///
    /// An empty result is `Empty`, not `Ready`: "no rows" is a
    /// first-class outcome with its own rendering.
    ///
    // ponytail: the screens that load rows land with the feature crates;
    // until then the tests are the only callers.
    #[allow(dead_code)]
    pub(crate) fn set_rows(&mut self, rows: Vec<Row>) {
        self.state.status = if rows.is_empty() {
            UiStatus::Empty
        } else {
            UiStatus::Ready
        };
        self.state.rows = rows;
    }

    /// Puts the screen into the failed state.
    ///
    // ponytail: the screens that load data land with the feature crates;
    // until then the tests are the only callers.
    #[allow(dead_code)]
    pub(crate) fn fail(&mut self, code: impl Into<String>, message: impl Into<String>) {
        self.state.status = UiStatus::Error {
            code: code.into(),
            message: message.into(),
            correlation_id: None,
        };
    }

    /// Moves the selection by `offset` rows, wrapping around.
    ///
    /// The rule lives here, not in the view: a view that computes the
    /// next row is a view with business logic in it.
    fn select_offset(&mut self, offset: isize) {
        let len = self.state.rows.len();
        if len == 0 {
            return;
        }
        let current = self
            .state
            .selected_id
            .as_deref()
            .and_then(|id| self.state.rows.iter().position(|row| row.id == id));
        let next = match current {
            None if offset > 0 => 0,
            None => len - 1,
            Some(index) => {
                let len = len as isize;
                (((index as isize + offset) % len + len) % len) as usize
            }
        };
        self.state.selected_id = Some(self.state.rows[next].id.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::{ShellCommand, ShellViewModel};
    use ui_kit::{Row, UiStatus};

    fn rows() -> Vec<Row> {
        vec![
            Row {
                id: "lead-1".to_string(),
                title: "Ada".to_string(),
                subtitle: None,
                pending_sync: false,
            },
            Row {
                id: "lead-2".to_string(),
                title: "Grace".to_string(),
                subtitle: None,
                pending_sync: false,
            },
        ]
    }

    #[test]
    fn a_new_screen_is_loading() {
        let shell = ShellViewModel::new("Projects");
        assert_eq!(shell.status(), &UiStatus::Loading);
        assert_eq!(shell.title, "Projects");
    }

    #[test]
    fn a_refresh_goes_back_to_loading() {
        let mut shell = ShellViewModel::new("Projects");
        shell.set_rows(rows());
        assert_eq!(shell.status(), &UiStatus::Ready);
        shell.apply(ShellCommand::Refresh);
        assert_eq!(shell.status(), &UiStatus::Loading);
    }

    #[test]
    fn no_rows_is_the_empty_state() {
        let mut shell = ShellViewModel::new("Projects");
        shell.set_rows(Vec::new());
        assert_eq!(shell.status(), &UiStatus::Empty);
    }

    #[test]
    fn a_retry_only_moves_a_retryable_screen() {
        let mut shell = ShellViewModel::new("Projects");
        shell.set_rows(rows());
        shell.apply(ShellCommand::Retry);
        assert_eq!(shell.status(), &UiStatus::Ready);

        shell.fail("E_BACKEND", "boom");
        shell.apply(ShellCommand::Retry);
        assert_eq!(shell.status(), &UiStatus::Loading);
    }

    #[test]
    fn a_selection_only_takes_an_existing_row() {
        let mut shell = ShellViewModel::new("Projects");
        shell.set_rows(rows());

        shell.apply(ShellCommand::Select("lead-1".to_string()));
        assert_eq!(shell.state.selected_id.as_deref(), Some("lead-1"));

        shell.apply(ShellCommand::Select("nope".to_string()));
        assert_eq!(shell.state.selected_id.as_deref(), Some("lead-1"));
    }

    #[test]
    fn the_selection_wraps_around() {
        let mut shell = ShellViewModel::new("Projects");
        shell.set_rows(rows());

        shell.apply(ShellCommand::SelectNext);
        assert_eq!(shell.state.selected_id.as_deref(), Some("lead-1"));

        shell.apply(ShellCommand::SelectNext);
        assert_eq!(shell.state.selected_id.as_deref(), Some("lead-2"));

        shell.apply(ShellCommand::SelectNext);
        assert_eq!(shell.state.selected_id.as_deref(), Some("lead-1"));

        shell.apply(ShellCommand::SelectPrevious);
        assert_eq!(shell.state.selected_id.as_deref(), Some("lead-2"));
    }

    #[test]
    fn an_empty_screen_has_no_selection() {
        let mut shell = ShellViewModel::new("Projects");
        shell.set_rows(Vec::new());
        shell.apply(ShellCommand::SelectNext);
        assert_eq!(shell.state.selected_id, None);
    }

    #[test]
    fn a_failure_carries_the_code_and_the_message() {
        let mut shell = ShellViewModel::new("Projects");
        shell.fail("E_BACKEND", "The service is unavailable");
        match shell.status() {
            UiStatus::Error { code, message, .. } => {
                assert_eq!(code, "E_BACKEND");
                assert_eq!(message, "The service is unavailable");
            }
            other => panic!("expected the error state, got {other:?}"),
        }
    }
}
