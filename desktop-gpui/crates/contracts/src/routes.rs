//! Typed routes and the strict deep-link parser.
//!
//! A route is a typed value, never a string parsed at the call site. The
//! grammar is `/<shell>/<resource>/<id>/<action>?`
//! (`PLAYBOOK_DESKTOP_GPUI.md` section 8.1).
//!
//! A deep link is a **remote command from another process** — a browser, a
//! mail client or a chat message can hand the app a URI. The parser is
//! therefore strict: no lenient fallback, no relative resolution, a scheme
//! and a host allowlist, a length cap, no control characters, and an id
//! format check. A deep link resolves to a route; it never grants a
//! permission.

use std::fmt;

use serde::{Deserialize, Serialize};
use url::Url;

/// The maximum length of a deep link. A URI longer than this is not a
/// route; it is an attempt to make the parser work.
pub const MAX_DEEP_LINK_LEN: usize = 2048;

/// The maximum length of an entity id in a route.
pub const MAX_ID_LEN: usize = 128;

/// The shell a route belongs to.
///
/// The shell selects the navigation tree and the default surface. It never
/// selects authorisation: a user in the `admin` shell without the
/// permission sees the shell and is refused the action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UserExperience {
    /// The ordinary user.
    App,
    /// The administrator.
    Admin,
    /// The external partner.
    Partner,
}

impl UserExperience {
    /// The wire spelling of the shell.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::App => "app",
            Self::Admin => "admin",
            Self::Partner => "partner",
        }
    }

    /// The shell a deep-link host names.
    #[must_use]
    pub fn from_host(host: &str) -> Option<Self> {
        match host {
            "app" => Some(Self::App),
            "admin" => Some(Self::Admin),
            "partner" => Some(Self::Partner),
            _ => None,
        }
    }
}

impl fmt::Display for UserExperience {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Where a deep link points.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeepLinkTarget {
    /// A project detail surface.
    ProjectDetail {
        /// The shell the link selects.
        experience: UserExperience,
        /// The project id.
        project_id: String,
    },
    /// A lead detail surface.
    LeadDetail {
        /// The shell the link selects.
        experience: UserExperience,
        /// The lead id.
        lead_id: String,
    },
    /// The settings surface.
    Settings {
        /// The shell the link selects.
        experience: UserExperience,
        /// The settings section, when the link names one.
        section: Option<String>,
    },
}

/// Why a deep link was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum DeepLinkError {
    /// The URI is empty, too long, carries a control character, or does not
    /// parse.
    #[error("invalid uri syntax")]
    InvalidUri,
    /// The scheme is not the one the packaging registered.
    #[error("unsupported scheme")]
    UnsupportedScheme,
    /// The host is not a known shell, or the path is not in the grammar.
    #[error("route not allowed or malformed")]
    DisallowedRoute,
    /// The id does not match the domain's id format.
    #[error("malformed entity id")]
    InvalidId,
}

/// Parse a deep link into the surface it names.
///
/// `expected_scheme` is the scheme the packaging registered — the
/// `Info.plist` URL scheme on macOS, the registry entry on Windows, the
/// `.desktop` file on Linux. A mismatch means the deep link silently never
/// fires, which is why the two are named from the same string.
pub fn parse_deep_link(raw: &str, expected_scheme: &str) -> Result<DeepLinkTarget, DeepLinkError> {
    if raw.is_empty() || raw.len() > MAX_DEEP_LINK_LEN || raw.chars().any(char::is_control) {
        return Err(DeepLinkError::InvalidUri);
    }

    let parsed = Url::parse(raw).map_err(|_| DeepLinkError::InvalidUri)?;
    if parsed.scheme() != expected_scheme {
        return Err(DeepLinkError::UnsupportedScheme);
    }

    // The host names the shell. The allowlist is what keeps a link from
    // another app's scheme family out of the router.
    let experience = parsed
        .host_str()
        .and_then(UserExperience::from_host)
        .ok_or(DeepLinkError::DisallowedRoute)?;

    let segments: Vec<&str> = parsed
        .path_segments()
        .map(|s| s.filter(|seg| !seg.is_empty()).collect())
        .unwrap_or_default();

    match segments.as_slice() {
        ["projects", project_id] => {
            if !is_safe_id(project_id) {
                return Err(DeepLinkError::InvalidId);
            }
            Ok(DeepLinkTarget::ProjectDetail {
                experience,
                project_id: (*project_id).to_string(),
            })
        }
        ["funnels", "leads", lead_id] => {
            if !is_safe_id(lead_id) {
                return Err(DeepLinkError::InvalidId);
            }
            Ok(DeepLinkTarget::LeadDetail {
                experience,
                lead_id: (*lead_id).to_string(),
            })
        }
        ["settings"] => Ok(DeepLinkTarget::Settings {
            experience,
            section: None,
        }),
        ["settings", section] if is_safe_id(section) => Ok(DeepLinkTarget::Settings {
            experience,
            section: Some((*section).to_string()),
        }),
        ["settings", _] => Err(DeepLinkError::InvalidId),
        _ => Err(DeepLinkError::DisallowedRoute),
    }
}

/// A typed in-app route.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Route {
    /// The shell the route belongs to.
    pub experience: UserExperience,
    /// The kind of entity.
    pub resource: String,
    /// The entity id.
    pub id: String,
    /// The optional verb.
    pub action: Option<String>,
}

impl Route {
    /// A route to an entity.
    #[must_use]
    pub fn new(
        experience: UserExperience,
        resource: impl Into<String>,
        id: impl Into<String>,
    ) -> Self {
        Self {
            experience,
            resource: resource.into(),
            id: id.into(),
            action: None,
        }
    }

    /// The route with an action.
    #[must_use]
    pub fn with_action(mut self, action: impl Into<String>) -> Self {
        self.action = Some(action.into());
        self
    }

    /// The path the router navigates to.
    #[must_use]
    pub fn path(&self) -> String {
        let mut path = format!("/{}/{}/{}", self.experience, self.resource, self.id);
        if let Some(action) = &self.action {
            path.push('/');
            path.push_str(action);
        }
        path
    }

    /// The deep link that names this route.
    #[must_use]
    pub fn deep_link(&self, scheme: &str) -> String {
        let mut link = format!("{scheme}://{}{}", self.experience, self.path());
        if let Some(action) = &self.action {
            link.push('/');
            link.push_str(action);
        }
        link
    }
}

/// Whether an entity id is safe to put in a route.
///
/// The id format is the domain's, not the parser's: the check is
/// deliberately narrow — ASCII alphanumerics plus `-`, `_` and `.` — so a
/// path segment can never carry a separator, a traversal or an escape.
#[must_use]
pub fn is_safe_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_ID_LEN
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

#[cfg(test)]
mod tests {
    use super::{DeepLinkError, DeepLinkTarget, UserExperience, is_safe_id, parse_deep_link};

    const SCHEME: &str = "acme";

    #[test]
    fn a_project_link_resolves_to_the_project_surface() {
        let target = parse_deep_link("acme://app/projects/p-1", SCHEME).expect("valid link");
        assert_eq!(
            target,
            DeepLinkTarget::ProjectDetail {
                experience: UserExperience::App,
                project_id: "p-1".to_string(),
            }
        );
    }

    #[test]
    fn the_host_selects_the_shell() {
        let target = parse_deep_link("acme://admin/projects/p-1", SCHEME).expect("valid link");
        assert!(matches!(
            target,
            DeepLinkTarget::ProjectDetail {
                experience: UserExperience::Admin,
                ..
            }
        ));
    }

    #[test]
    fn a_lead_link_resolves_to_the_lead_surface() {
        let target = parse_deep_link("acme://app/funnels/leads/l-9", SCHEME).expect("valid link");
        assert_eq!(
            target,
            DeepLinkTarget::LeadDetail {
                experience: UserExperience::App,
                lead_id: "l-9".to_string(),
            }
        );
    }

    #[test]
    fn a_settings_link_carries_its_section() {
        let target = parse_deep_link("acme://app/settings/security", SCHEME).expect("valid link");
        assert_eq!(
            target,
            DeepLinkTarget::Settings {
                experience: UserExperience::App,
                section: Some("security".to_string()),
            }
        );
    }

    #[test]
    fn another_scheme_is_refused() {
        assert_eq!(
            parse_deep_link("https://app/projects/p-1", SCHEME),
            Err(DeepLinkError::UnsupportedScheme)
        );
    }

    #[test]
    fn an_unknown_host_is_refused() {
        assert_eq!(
            parse_deep_link("acme://evil/projects/p-1", SCHEME),
            Err(DeepLinkError::DisallowedRoute)
        );
    }

    #[test]
    fn a_route_outside_the_grammar_is_refused() {
        assert_eq!(
            parse_deep_link("acme://app/secrets/p-1", SCHEME),
            Err(DeepLinkError::DisallowedRoute)
        );
    }

    #[test]
    fn a_traversal_id_is_refused() {
        // The URI parser normalises the dot segment away, so the link
        // resolves to a route that is not in the grammar. Either way it
        // never reaches a surface.
        assert_eq!(
            parse_deep_link("acme://app/projects/..", SCHEME),
            Err(DeepLinkError::DisallowedRoute)
        );
        // An encoded separator stays encoded, so the id check catches it.
        assert_eq!(
            parse_deep_link("acme://app/projects/a%2Fb", SCHEME),
            Err(DeepLinkError::InvalidId)
        );
    }

    #[test]
    fn a_control_character_is_refused_before_parsing() {
        assert_eq!(
            parse_deep_link("acme://app/projects/p\n1", SCHEME),
            Err(DeepLinkError::InvalidUri)
        );
    }

    #[test]
    fn an_over_long_link_is_refused() {
        let long = format!("acme://app/projects/{}", "a".repeat(2048));
        assert_eq!(
            parse_deep_link(&long, SCHEME),
            Err(DeepLinkError::InvalidUri)
        );
    }

    #[test]
    fn an_empty_link_is_refused() {
        assert_eq!(parse_deep_link("", SCHEME), Err(DeepLinkError::InvalidUri));
    }

    #[test]
    fn the_id_format_is_narrow() {
        assert!(is_safe_id("p-1_2.3"));
        assert!(!is_safe_id(""));
        assert!(!is_safe_id("a/b"));
        assert!(!is_safe_id("a b"));
        assert!(!is_safe_id(&"a".repeat(129)));
    }
}
