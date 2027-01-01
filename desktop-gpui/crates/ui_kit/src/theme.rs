//! The theme — the design tokens resolved into the colors the GPUI tree
//! paints with.
//!
//! The tokens themselves live in `tokens.rs` and stay portable; this
//! module is the boundary that turns them into GPUI types, so the whole
//! file is behind the `ui` feature.

use gpui::Rgba;

use crate::UiStatus;
use crate::tokens;

/// The resolved color set of one theme.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Theme {
    /// The background of the application shell.
    pub background: Rgba,
    /// The background of a raised surface.
    pub surface: Rgba,
    /// The border between surfaces.
    pub border: Rgba,
    /// The primary text color.
    pub foreground: Rgba,
    /// The secondary text color.
    pub muted: Rgba,
    /// The accent color.
    pub accent: Rgba,
    /// The color of a destructive affordance.
    pub danger: Rgba,
    /// The color of a warning affordance.
    pub warning: Rgba,
}

impl Theme {
    /// The dark theme — the only theme the shell ships today.
    pub fn dark() -> Self {
        Self {
            background: gpui::rgba(tokens::BACKGROUND),
            surface: gpui::rgba(tokens::SURFACE),
            border: gpui::rgba(tokens::BORDER),
            foreground: gpui::rgba(tokens::FOREGROUND),
            muted: gpui::rgba(tokens::MUTED),
            accent: gpui::rgba(tokens::ACCENT),
            danger: gpui::rgba(tokens::DANGER),
            warning: gpui::rgba(tokens::WARNING),
        }
    }

    /// The color a status is painted in.
    ///
    /// Errors are red, offline and policy-blocked are amber, everything
    /// else is the muted foreground. The mapping lives here so no view has
    /// to know the palette.
    pub fn status_color(&self, status: &UiStatus) -> Rgba {
        match status {
            UiStatus::Error { .. } => self.danger,
            UiStatus::Offline | UiStatus::PolicyBlocked { .. } => self.warning,
            UiStatus::Ready => self.accent,
            UiStatus::Loading
            | UiStatus::Empty
            | UiStatus::Forbidden { .. }
            | UiStatus::NotFound => self.muted,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Theme, UiStatus};

    #[test]
    fn errors_are_dangerous_and_offline_is_a_warning() {
        let theme = Theme::dark();
        let error = UiStatus::Error {
            code: "E".to_string(),
            message: "boom".to_string(),
            correlation_id: None,
        };
        assert_eq!(theme.status_color(&error), theme.danger);
        assert_eq!(theme.status_color(&UiStatus::Offline), theme.warning);
    }

    #[test]
    fn the_foreground_stands_out_from_the_background() {
        let theme = Theme::dark();
        assert_ne!(theme.foreground, theme.background);
        assert_ne!(theme.foreground, theme.surface);
    }
}
