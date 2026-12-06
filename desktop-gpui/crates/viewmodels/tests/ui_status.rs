//! Exhaustive `UiStatus` transition tests over the headless view-model.
//!
//! This is the default gate's substantive UI assertion: every one of the
//! eight states is reachable, every state renders a **distinct** one, and
//! no GPU, no display and no platform dev library is involved.
//!
//! The three distinctions that are easy to lose are asserted here:
//!
//! - `Empty` is not `Error`: an empty list is a first-class outcome.
//! - `Forbidden` is not `PolicyBlocked`: the first is the user's
//!   permission, the second is the operator's policy.
//! - `Offline` and `Error` are the only retryable states.

use contracts::{AppError, ErrorKind, UiStatus};
use viewmodels::{Note, NotesCommand, NotesPort, NotesViewModel};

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

fn failing_port(kind: ErrorKind) -> FakePort {
    FakePort {
        result: Err(AppError::new(kind, "boom")),
    }
}

/// Every state the slice can be in, with the error kind that produces it.
fn every_state_and_its_cause() -> Vec<(UiStatus, ErrorKind)> {
    vec![
        (UiStatus::Loading, ErrorKind::Internal),
        (UiStatus::Ready, ErrorKind::Internal),
        (UiStatus::Empty, ErrorKind::Internal),
        (
            UiStatus::Forbidden {
                required_permission: None,
            },
            ErrorKind::Forbidden,
        ),
        (UiStatus::NotFound, ErrorKind::NotFound),
        (UiStatus::Offline, ErrorKind::Offline),
        (
            UiStatus::Error {
                code: "server".to_string(),
                message: "boom".to_string(),
                correlation_id: None,
            },
            ErrorKind::Server,
        ),
        (
            UiStatus::PolicyBlocked {
                reason: "no downloads".to_string(),
            },
            ErrorKind::Policy,
        ),
    ]
}

#[test]
fn every_state_is_reachable_and_distinct() {
    let mut seen: Vec<UiStatus> = Vec::new();

    // Loading is the initial state.
    let vm = NotesViewModel::new();
    seen.push(vm.status().clone());

    // Ready and Empty come from the port.
    let mut ready = NotesViewModel::new();
    ready.dispatch(NotesCommand::Refresh, &port_with(vec![note("n-1")]));
    seen.push(ready.status().clone());

    let mut empty = NotesViewModel::new();
    empty.dispatch(NotesCommand::Refresh, &port_with(vec![]));
    seen.push(empty.status().clone());

    // The rest come from a failure.
    for (expected, kind) in [
        (
            UiStatus::Forbidden {
                required_permission: None,
            },
            ErrorKind::Forbidden,
        ),
        (UiStatus::NotFound, ErrorKind::NotFound),
        (UiStatus::Offline, ErrorKind::Offline),
        (
            UiStatus::Error {
                code: "server".to_string(),
                message: "boom".to_string(),
                correlation_id: None,
            },
            ErrorKind::Server,
        ),
        (
            UiStatus::PolicyBlocked {
                reason: "boom".to_string(),
            },
            ErrorKind::Policy,
        ),
    ] {
        let mut vm = NotesViewModel::new();
        vm.dispatch(NotesCommand::Refresh, &failing_port(kind));
        assert_eq!(
            vm.status(),
            &expected,
            "{kind:?} must map onto {expected:?}"
        );
        seen.push(vm.status().clone());
    }

    // Eight states, eight distinct values.
    assert_eq!(seen.len(), 8);
    let mut unique = seen.clone();
    unique.sort_by_key(|status| format!("{status:?}"));
    unique.dedup();
    assert_eq!(unique.len(), 8, "every state must be distinct: {seen:?}");
}

/// The contract every state must satisfy: the four predicates.
fn contract_of(status: &UiStatus) -> (bool, bool, bool, bool) {
    (
        status.is_loading(),
        status.is_settled(),
        status.is_retryable(),
        status.is_empty(),
    )
}

#[test]
fn every_state_matches_the_documented_contract() {
    // (loading, settled, retryable, empty)
    let expected = [
        (true, false, false, false), // Loading
        (false, true, false, false), // Ready
        (false, true, false, true),  // Empty
        (false, true, false, false), // Forbidden
        (false, true, false, false), // NotFound
        (false, true, true, false),  // Offline
        (false, true, true, false),  // Error
        (false, true, false, false), // PolicyBlocked
    ];
    let states: Vec<UiStatus> = every_state_and_its_cause()
        .into_iter()
        .map(|(status, _)| status)
        .collect();
    assert_eq!(states.len(), expected.len());
    for (status, want) in states.iter().zip(expected) {
        assert_eq!(
            contract_of(status),
            want,
            "{status:?} must match the contract"
        );
    }
}

#[test]
fn empty_is_not_an_error() {
    let mut vm = NotesViewModel::new();
    vm.dispatch(NotesCommand::Refresh, &port_with(vec![]));
    assert_eq!(vm.status(), &UiStatus::Empty);
    assert!(!vm.status().is_retryable());
    assert!(
        vm.state().last_error.is_none(),
        "an empty list is not a failure"
    );
}

#[test]
fn forbidden_is_not_policy_blocked() {
    let mut forbidden = NotesViewModel::new();
    forbidden.dispatch(NotesCommand::Refresh, &failing_port(ErrorKind::Forbidden));
    assert_eq!(
        forbidden.status(),
        &UiStatus::Forbidden {
            required_permission: None,
        }
    );

    let mut blocked = NotesViewModel::new();
    blocked.dispatch(NotesCommand::Refresh, &failing_port(ErrorKind::Policy));
    assert_eq!(
        blocked.status(),
        &UiStatus::PolicyBlocked {
            reason: "boom".to_string(),
        }
    );

    assert_ne!(
        forbidden.status(),
        blocked.status(),
        "the user's permission and the operator's policy are different states"
    );
}

#[test]
fn only_offline_and_error_offer_a_retry() {
    let mut offline = NotesViewModel::new();
    offline.dispatch(NotesCommand::Refresh, &failing_port(ErrorKind::Offline));
    assert!(offline.status().is_retryable());

    let mut error = NotesViewModel::new();
    error.dispatch(NotesCommand::Refresh, &failing_port(ErrorKind::Server));
    assert!(error.status().is_retryable());

    let mut forbidden = NotesViewModel::new();
    forbidden.dispatch(NotesCommand::Refresh, &failing_port(ErrorKind::Forbidden));
    assert!(!forbidden.status().is_retryable());
}

#[test]
fn a_retry_recovers_from_a_retryable_state() {
    let mut vm = NotesViewModel::new();
    vm.dispatch(NotesCommand::Refresh, &failing_port(ErrorKind::Offline));
    assert_eq!(vm.status(), &UiStatus::Offline);

    vm.dispatch(NotesCommand::Retry, &port_with(vec![note("n-1")]));
    assert_eq!(vm.status(), &UiStatus::Ready);
    assert_eq!(vm.notes().len(), 1);
}

#[test]
fn a_failed_load_clears_the_stale_notes() {
    let mut vm = NotesViewModel::new();
    vm.dispatch(NotesCommand::Refresh, &port_with(vec![note("n-1")]));
    assert_eq!(vm.notes().len(), 1);

    vm.dispatch(NotesCommand::Refresh, &failing_port(ErrorKind::Server));
    assert!(
        vm.notes().is_empty(),
        "a failed load must not leave stale rows"
    );
    assert!(matches!(vm.status(), UiStatus::Error { .. }));
}
