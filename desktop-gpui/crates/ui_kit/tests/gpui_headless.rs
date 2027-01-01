//! The headless GPUI test.
//!
//! It proves the UI half with NO display, NO GPU and NO X server: the
//! widget tree is built, the shared status widget renders, and the
//! view-model state survives the round trip through an entity.
//!
//! The test is gated behind the `ui` feature (see `Cargo.toml`), so the
//! default gate never compiles it and never links a GPU binary.

use gpui::prelude::*;
use gpui::{Component, Context, Render, TestAppContext, Window, div};

use ui_kit::{Row, StatusView, UiStatus};

/// A probe view: it renders the shared status widget and keeps a
/// view-model-shaped state.
struct Probe {
    status: UiStatus,
    rows: Vec<Row>,
}

impl Probe {
    fn new() -> Self {
        Self {
            status: UiStatus::Loading,
            rows: Vec::new(),
        }
    }
}

impl Render for Probe {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl gpui::IntoElement {
        div()
            .flex()
            .flex_col()
            .child(Component::new(StatusView::new(self.status.clone())))
            .children(self.rows.iter().map(|row| div().child(row.title.clone())))
    }
}

#[gpui::test]
async fn the_status_widget_renders_headless(cx: &mut TestAppContext) {
    let handle = cx.add_window(|_window, _cx| Probe::new());

    // The window has a root view, so the entity tree is alive.
    let probe = cx
        .update(|app| handle.root(app))
        .expect("the window has a root view");

    cx.update(|app| {
        probe.update(app, |probe, _cx| {
            probe.status = UiStatus::Ready;
            probe.rows.push(Row {
                id: "lead-1".to_string(),
                title: "Ada".to_string(),
                subtitle: None,
                pending_sync: false,
            });
        });
    });

    cx.read(|app| {
        let probe = probe.read(app);
        assert_eq!(probe.status, UiStatus::Ready);
        assert_eq!(probe.rows.len(), 1);
    });
}

#[gpui::test]
async fn the_window_list_is_reachable_headless(cx: &mut TestAppContext) {
    let _handle = cx.add_window(|_window, _cx| Probe::new());
    assert_eq!(cx.windows().len(), 1);
}
