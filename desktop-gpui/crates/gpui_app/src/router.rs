//! The router — deep links and in-app navigation.
//!
//! A deep link is a command from ANOTHER process: a browser, a mail
//! client or a chat message hands the app a URI. It is untrusted input,
//! so the parsing rules — the scheme and host allowlists, the id format,
//! the length cap, the control-character rejection — live in
//! `contracts::routes`, the one place they are implemented and tested.
//! This module only maps a parsed target onto the screens the app has.
//!
//! A deep link NAVIGATES. It never mutates: the destination is shown and
//! the user decides what happens next (`PLAYBOOK_DESKTOP_GPUI.md` §8.2).

use contracts::routes::{DeepLinkError, DeepLinkTarget, UserExperience, parse_deep_link};

/// The URI scheme the packaging registers — the `Info.plist` URL scheme on
/// macOS, the registry entry on Windows, the `.desktop` file on Linux.
///
/// The scheme is the product token, the same string the renamed `[[bin]]`
/// carries and the packaging registers. `scripts/rename.sh` substitutes
/// the placeholder, so the parser and the registration cannot drift: a
/// mismatch means the deep link silently never fires.
pub(crate) const SCHEME: &str = "<app>";

/// A screen of the application.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Screen {
    /// The project list.
    Projects,
    /// One project.
    Project(String),
    /// One lead.
    Lead(String),
    /// The settings surface, with the section the link named.
    Settings(Option<String>),
}

impl Screen {
    /// The title the shell shows for this screen.
    #[must_use]
    pub(crate) fn title(&self) -> String {
        match self {
            Self::Projects => "Projects".to_string(),
            Self::Project(id) => format!("Project {id}"),
            // One lead.
            Self::Lead(id) => format!("Lead {id}"),
            Self::Settings(None) => "Settings".to_string(),
            Self::Settings(Some(section)) => format!("Settings / {section}"),
        }
    }
}

/// Where a deep link points: a shell and a screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Destination {
    /// The shell the link selects.
    pub(crate) shell: UserExperience,
    /// The screen the link names.
    pub(crate) screen: Screen,
}

/// Resolves a deep link against the registered scheme.
pub(crate) fn resolve_deep_link(raw: &str) -> Result<Destination, DeepLinkError> {
    resolve_deep_link_for(raw, SCHEME)
}

/// Resolves a deep link against an explicit scheme.
///
/// The scheme is a parameter, not a constant, because the packaging
/// registers it per product and the parser must be told which one the
/// process owns — otherwise another app's links land here.
pub(crate) fn resolve_deep_link_for(raw: &str, scheme: &str) -> Result<Destination, DeepLinkError> {
    let target = parse_deep_link(raw, scheme)?;
    let (shell, screen) = match target {
        DeepLinkTarget::ProjectDetail {
            experience,
            project_id,
        } => (experience, Screen::Project(project_id)),
        DeepLinkTarget::LeadDetail {
            experience,
            lead_id,
        } => (experience, Screen::Lead(lead_id)),
        DeepLinkTarget::Settings {
            experience,
            section,
        } => (experience, Screen::Settings(section)),
    };
    Ok(Destination { shell, screen })
}

#[cfg(test)]
mod tests {
    use super::{Screen, resolve_deep_link_for};
    use contracts::routes::{DeepLinkError, UserExperience};

    #[test]
    fn a_project_link_names_the_shell_and_the_project() {
        let destination =
            resolve_deep_link_for("app://app/projects/p-1", "app").expect("valid link");
        assert_eq!(destination.shell, UserExperience::App);
        assert_eq!(destination.screen, Screen::Project("p-1".to_string()));
    }

    #[test]
    fn a_lead_link_names_the_shell_and_the_lead() {
        let destination =
            resolve_deep_link_for("app://partner/funnels/leads/l-9", "app").expect("valid link");
        assert_eq!(destination.shell, UserExperience::Partner);
        assert_eq!(destination.screen, Screen::Lead("l-9".to_string()));
    }

    #[test]
    fn a_settings_link_may_name_a_section() {
        let destination =
            resolve_deep_link_for("app://admin/settings/diagnostics", "app").expect("valid link");
        assert_eq!(destination.shell, UserExperience::Admin);
        assert_eq!(
            destination.screen,
            Screen::Settings(Some("diagnostics".to_string()))
        );
    }

    #[test]
    fn another_scheme_is_refused() {
        assert_eq!(
            resolve_deep_link_for("other://app/projects/p-1", "app"),
            Err(DeepLinkError::UnsupportedScheme)
        );
    }

    #[test]
    fn an_unknown_shell_is_refused() {
        assert_eq!(
            resolve_deep_link_for("app://evil/projects/p-1", "app"),
            Err(DeepLinkError::DisallowedRoute)
        );
    }

    #[test]
    fn a_malformed_id_is_refused() {
        assert_eq!(
            resolve_deep_link_for("app://app/projects/p%2F1", "app"),
            Err(DeepLinkError::InvalidId)
        );
    }

    #[test]
    fn a_control_character_is_refused() {
        assert_eq!(
            resolve_deep_link_for("app://app/projects/p\u{0007}1", "app"),
            Err(DeepLinkError::InvalidUri)
        );
    }
}
