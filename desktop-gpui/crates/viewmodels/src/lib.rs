//! viewmodels — the headless view-model layer of the `<app>` desktop app.
//!
//! The `UiStatus` state machines and the command dispatch, with NO gpui
//! dependency. That is what makes the default gate meaningful on a
//! headless box: the whole presentation contract is testable with no
//! display, no GPU and no platform dev libraries. The GPUI views read
//! this layer's state; they never own it.
//!
//! The layer rule (`PLAYBOOK_DESKTOP_GPUI.md` section 5.3): a view-model
//! holds state and takes commands. It never renders and never calls HTTP,
//! SQL or the OS directly — the world arrives through a port the
//! view-model declares.

#![forbid(unsafe_code)]

pub mod notes_vm;

pub use contracts::UiStatus;
pub use notes_vm::{Note, NotesCommand, NotesPort, NotesState, NotesViewModel, status_for};
