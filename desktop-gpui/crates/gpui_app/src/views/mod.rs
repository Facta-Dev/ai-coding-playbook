//! The GPUI views of the application.
//!
//! `render()` stays pure: it reads the pre-computed view-model state,
//! applies the theme tokens and wires the actions. No I/O, no network, no
//! sorting (`PLAYBOOK_DESKTOP_GPUI.md` §4.1, item 3).
//!
//! The vertical slices — `identity`, `projects`, `funnels`, `campaigns`,
//! `tenants`, `usage_billing`, `settings_policy` — land with their
//! feature crates. Each of them gets a view of this shape: a view-model,
//! a view, and nothing else.

use std::any::TypeId;

use ui_kit::gpui::prelude::*;
use ui_kit::gpui::{Component, Context, ElementId, Window, div, px};
use ui_kit::{Row, StatusView, Theme, tokens};

use crate::actions;
use crate::app_bootstrap::{Bootstrap, GpuMode};
use crate::router::Destination;
use crate::viewmodels::{ShellCommand, ShellViewModel};

/// The application shell: the sidebar, the title and the current screen.
#[derive(Debug)]
pub(crate) struct AppShell {
    vm: ShellViewModel,
    theme: Theme,
    boot: Bootstrap,
    destination: Destination,
}

impl AppShell {
    /// Creates the shell for a destination and the boot state.
    pub(crate) fn new(destination: Destination, boot: Bootstrap) -> Self {
        let vm = ShellViewModel::new(destination.screen.title());
        Self {
            vm,
            theme: Theme::dark(),
            boot,
            destination,
        }
    }

    /// The view-model behind the shell.
    pub(crate) fn vm(&self) -> &ShellViewModel {
        &self.vm
    }

    /// Starts the service bridge.
    ///
    /// A background task turns service events into view-model updates, so
    /// the UI thread never blocks on a service (`PLAYBOOK_DESKTOP_GPUI.md`
    /// §4.2). The task stops when the app cancels the token or the
    /// channel closes.
    pub(crate) fn start_bridge(&mut self, cx: &mut Context<Self>) {
        let mut events = self.boot.take_events();
        let cancel = self.boot.cancel_token();
        cx.spawn(async move |this, cx| {
            loop {
                tokio::select! {
                    biased;
                    () = cancel.cancelled() => break,
                    event = events.recv() => {
                        let Some(event) = event else { break };
                        let _ = this.update(cx, |shell, cx| {
                            shell.vm.state.banner =
                                Some(format!("{} for {}", event.kind, event.entity));
                            cx.notify();
                        });
                    }
                }
            }
        })
        .detach();
    }

    /// Binds the shell's actions to the view-model's commands.
    ///
    /// The action carries no data and the command carries the rule: the
    /// view never decides what a refresh means.
    fn bind_actions(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        cx.on_action(
            TypeId::of::<actions::Refresh>(),
            window,
            |shell, _, _, _, cx| {
                shell.vm.apply(ShellCommand::Refresh);
                cx.notify();
            },
        );
        cx.on_action(
            TypeId::of::<actions::SelectNext>(),
            window,
            |shell, _, _, _, cx| {
                shell.vm.apply(ShellCommand::SelectNext);
                cx.notify();
            },
        );
        cx.on_action(
            TypeId::of::<actions::SelectPrevious>(),
            window,
            |shell, _, _, _, cx| {
                shell.vm.apply(ShellCommand::SelectPrevious);
                cx.notify();
            },
        );
    }

    /// One row of the list surface.
    ///
    /// Clicking a row selects it: the command carries the id, the
    /// view-model decides whether the selection is legal.
    fn row(
        &self,
        row: &Row,
        index: usize,
        selected: Option<&str>,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let theme = self.theme;
        let id = row.id.clone();
        let title = row.title.clone();
        let subtitle = row.subtitle.clone();
        let pending = row.pending_sync;
        let is_selected = selected == Some(id.as_str());
        div()
            .flex()
            .flex_col()
            .gap(px(tokens::SPACING_SM))
            .p(px(tokens::SPACING_MD))
            .rounded(px(tokens::RADIUS))
            .bg(if is_selected {
                theme.surface
            } else {
                theme.background
            })
            // The id makes the row a stateful element, and a stateful
            // element is the one that carries a click handler.
            .id(ElementId::named_usize("row", index))
            .on_click(cx.listener(move |shell: &mut AppShell, _, _, cx| {
                shell.vm.apply(ShellCommand::Select(id.clone()));
                cx.notify();
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(tokens::SPACING_SM))
                    .child(div().text_sm().text_color(theme.foreground).child(title))
                    .when(pending, |this| {
                        this.child(
                            div()
                                .text_sm()
                                .text_color(theme.warning)
                                .child("pending sync"),
                        )
                    }),
            )
            .when_some(subtitle, |this, subtitle| {
                this.child(div().text_sm().text_color(theme.muted).child(subtitle))
            })
    }
}

impl Render for AppShell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.bind_actions(window, cx);

        let theme = self.theme;
        let shell = self.destination.shell.as_str();
        let title = self.vm().title.clone();
        let status = self.vm().status().clone();
        let rows = self.vm().state.rows.clone();
        let selected = self.vm().state.selected_id.clone();
        let banner = self.vm().state.banner.clone();
        let software = self.boot.gpu_mode() == GpuMode::Software;

        div()
            .flex()
            .size_full()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(
                // The sidebar: the shell's chrome. It says where the user
                // is, never what the screen contains.
                div()
                    .flex()
                    .flex_col()
                    .w(px(tokens::SIDEBAR_WIDTH))
                    .h_full()
                    .gap(px(tokens::SPACING_SM))
                    .p(px(tokens::SPACING_LG))
                    .bg(theme.surface)
                    .child(div().text_sm().text_color(theme.muted).child(shell))
                    .child(div().text_sm().text_color(theme.accent).child(title))
                    // The GPU-safe mode is visible, not silent: a user on
                    // a box without a working driver has to know why the
                    // UI feels slow.
                    .when(software, |this| {
                        this.child(
                            div()
                                .text_sm()
                                .text_color(theme.warning)
                                .child("software rendering"),
                        )
                    }),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .gap(px(tokens::SPACING_LG))
                    .p(px(tokens::SPACING_LG))
                    // The status widget renders all eight states, so the
                    // shell never branches on the status itself.
                    .child(Component::new(StatusView::new(status.clone())))
                    // The retry affordance appears only where a retry can
                    // help: a forbidden screen would fail the same way
                    // twice.
                    .when(status.is_retryable(), |this| {
                        this.child(
                            div()
                                .text_sm()
                                .text_color(theme.accent)
                                .id("retry")
                                .on_click(cx.listener(
                                    |shell: &mut AppShell, _, _, cx| {
                                        shell.vm.apply(ShellCommand::Retry);
                                        cx.notify();
                                    },
                                ))
                                .child("Retry"),
                        )
                    })
                    // The banner is transient: clicking it dismisses it.
                    .when_some(banner, |this, banner| {
                        this.child(
                            div()
                                .text_sm()
                                .text_color(theme.warning)
                                .id("banner")
                                .on_click(cx.listener(
                                    |shell: &mut AppShell, _, _, cx| {
                                        shell.vm.apply(ShellCommand::DismissBanner);
                                        cx.notify();
                                    },
                                ))
                                .child(banner),
                        )
                    })
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(tokens::SPACING_SM))
                            .children(rows.iter().enumerate().map(|(index, row)| {
                                self.row(row, index, selected.as_deref(), cx)
                            })),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::AppShell;
    use crate::app_bootstrap::Bootstrap;
    use crate::router::{Destination, Screen};
    use contracts::UserExperience;
    use services::PolicyLayers;

    #[test]
    fn the_shell_takes_its_title_from_the_screen() {
        let boot = Bootstrap::new(PolicyLayers::default(), false);
        let destination = Destination {
            shell: UserExperience::App,
            screen: Screen::Projects,
        };
        let shell = AppShell::new(destination, boot);
        assert_eq!(shell.vm().title, "Projects");
    }
}
