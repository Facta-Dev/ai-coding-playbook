//! The shared renderer for every [`UiStatus`].
//!
//! One widget renders all eight states, so no view ever has to branch on
//! the status to pick a color, a label or an affordance. The view layer
//! owns the data; this module owns the presentation of the state itself.
//!
//! The widget is stateless, so it is a `RenderOnce` component: the parent
//! embeds it with `Component::new(...)` and the framework builds it per
//! frame. No entity, no identity, nothing to keep in sync.

use gpui::prelude::*;
use gpui::{App, Window, div, px};

use crate::UiStatus;
use crate::theme::Theme;
use crate::tokens;

/// The widget that renders a status.
///
/// It carries no state of its own beyond the status it shows, so it is
/// cheap to rebuild on every frame.
#[derive(Debug, Clone)]
pub struct StatusView {
    status: UiStatus,
    theme: Theme,
}

impl StatusView {
    /// Creates a status view for `status`.
    pub fn new(status: UiStatus) -> Self {
        Self {
            status,
            theme: Theme::dark(),
        }
    }

    /// Creates a status view for `status` with an explicit theme.
    pub fn with_theme(status: UiStatus, theme: Theme) -> Self {
        Self { status, theme }
    }

    /// The status this view renders.
    pub const fn status(&self) -> &UiStatus {
        &self.status
    }
}

impl RenderOnce for StatusView {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let color = self.theme.status_color(&self.status);

        div()
            .flex()
            .flex_col()
            .gap(px(tokens::SPACING_SM))
            .p(px(tokens::SPACING_LG))
            .rounded(px(tokens::RADIUS))
            .bg(self.theme.surface)
            .border_1()
            .border_color(self.theme.border)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(tokens::SPACING_MD))
                    .child(div().size_6().rounded_full().bg(color).flex_shrink_0())
                    .child(
                        div()
                            .text_sm()
                            .text_color(self.theme.foreground)
                            .child(self.status.label()),
                    ),
            )
            // A retry affordance only where a retry can actually help:
            // a forbidden screen would fail the same way twice.
            .when(self.status.is_retryable(), |this| {
                this.child(
                    div()
                        .text_sm()
                        .text_color(self.theme.muted)
                        .child("Retry when the problem is fixed."),
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use super::StatusView;
    use crate::UiStatus;

    #[test]
    fn the_view_keeps_the_status_it_was_built_with() {
        let status = UiStatus::PolicyBlocked {
            reason: "no downloads".to_string(),
        };
        let view = StatusView::new(status.clone());
        assert_eq!(view.status(), &status);
    }

    #[test]
    fn every_status_has_a_label() {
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
            UiStatus::Error {
                code: "E".to_string(),
                message: "boom".to_string(),
                correlation_id: None,
            },
        ] {
            assert!(!status.label().is_empty());
        }
    }
}
