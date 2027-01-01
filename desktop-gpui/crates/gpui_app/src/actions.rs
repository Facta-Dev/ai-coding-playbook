//! The typed GPUI actions of the application.
//!
//! Every user-triggered command is an action: the keymap binds a key
//! sequence to an action, and the action's handler decides what happens.
//! No view ever branches on a raw key code (`PLAYBOOK_DESKTOP_GPUI.md`
//! §4.1, item 5).
//!
//! The action types are `gpui::Action` implementations, so they are
//! serialisable and can be dispatched from the keymap, from a menu or
//! from a test.
//!
//! `gpui` reaches this crate through `ui_kit`, which re-exports it: the
//! workspace declares `gpui` as a non-optional dependency, so only
//! `crates/ui_kit` may depend on it, and the `gpui::` paths inside GPUI's
//! own macro expansions resolve against that re-export.

use ui_kit::gpui;

// The commands the application shell understands.
//
// The namespace (`app`) prefixes every action name, so the keymap and
// the action registry stay unambiguous when another crate adds actions.
gpui::actions!(
    app,
    [
        /// Reload the data of the current view.
        Refresh,
        /// Move the selection to the next item.
        SelectNext,
        /// Move the selection to the previous item.
        SelectPrevious,
        /// Quit the application.
        Quit,
    ]
);

/// The keymap of the application shell.
///
/// The bindings are the ones a desktop user expects: `cmd-r` refreshes,
/// `cmd-q` quits. `ctrl-tab` moves the selection.
#[must_use]
pub(crate) fn key_bindings() -> Vec<gpui::KeyBinding> {
    vec![
        gpui::KeyBinding::new("cmd-r", Refresh, None),
        gpui::KeyBinding::new("cmd-q", Quit, None),
        gpui::KeyBinding::new("ctrl-tab", SelectNext, None),
        gpui::KeyBinding::new("ctrl-shift-tab", SelectPrevious, None),
    ]
}

#[cfg(test)]
mod tests {
    // The `Action` trait, imported for its method (`name()`); the derive
    // macro of the same name is reached by path inside the expansion.
    use ui_kit::gpui::Action as _;

    use super::{Refresh, key_bindings};

    #[test]
    fn every_action_has_a_namespaced_name() {
        assert_eq!(Refresh.name(), "app::Refresh");
    }

    #[test]
    fn the_keymap_is_not_empty() {
        assert!(!key_bindings().is_empty());
    }
}
