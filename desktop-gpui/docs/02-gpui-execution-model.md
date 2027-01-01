# 02 — The GPUI execution model

Entities, views, elements, actions, and the foreground-thread discipline.

Playbook: `PLAYBOOK_DESKTOP_GPUI.md` §4.

## The core primitives

| Primitive | What it is | Where it lives in this kit |
|-----------|------------|----------------------------|
| **Application** | The owner of the foreground thread and the window server | `crates/gpui_app/src/main.rs` |
| **App** | The application context: the foreground state, the entity registry, the actions | `crates/gpui_app/src/app_bootstrap.rs` |
| **`Context<T>`** | The handle to one entity's state and its subscriptions | everywhere a view is defined |
| **Entity** | A retained piece of state with an id, owned by the app | `crates/gpui_app/src/viewmodels/` |
| **View** | An entity that implements `Render` | `crates/gpui_app/src/views/` |
| **Element** | A node in the render tree, built fresh each frame | the render functions |
| **Action** | A typed, clonable command with data | `crates/gpui_app/src/actions.rs` |
| **Observer** | A callback fired when an entity changes | the view-models |
| **Subscription** | A live link between an observer and an entity | the view-models |

## The verified 0.2.2 API

These are the shapes that differ from the Zed-internal gpui most examples
were written against. Getting them wrong is a compile error, not a subtle
bug — but knowing them up front saves the round trip.

```rust
// The entrypoint. NOT App::new().
Application::new().run(|cx: &mut App| {
    cx.open_window(WindowOptions { ..Default::default() }, |_window, cx| {
        cx.new(|_| RootView::new())
    })
    .expect("failed to open the main window");
    cx.activate(true);
});
```

```rust
// The render signature in 0.2.2 takes THREE parameters.
impl Render for RootView {
    fn render(&mut self, window: &mut gpui::Window, cx: &mut Context<Self>) -> impl IntoElement {
        gpui::div().child(...)
    }
}
```

```rust
// div() is gpui::div(), not a prelude import.
use gpui::prelude::*;   // ParentElement, IntoElement, Styled, ...

gpui::div()
    .flex_grow()
    .child(gpui::div().child("hello"))
```

```rust
// cx.new takes FnOnce(&mut Context<T>) -> T.
let entity = cx.new(|cx| MyView::new(cx));
```

`Application::headless()` exists for the headless harness.

## The foreground thread

`App` and `Context<T>` are **not `Send`**. Everything that touches an
entity runs on the foreground thread:

- the render function,
- the action handlers,
- the subscription callbacks,
- the observer callbacks.

### What may not happen there

- A network call. Ever.
- A SQLite query, even a fast one.
- A large sort or a full-collection fold during a render.
- A blocking read of a file the user is waiting on.
- A CPU-heavy parse (a large JSON payload, a certificate chain, an
  archive).

### What must happen there

- Reading the state the render needs.
- Dispatching a typed action.
- Applying a result that arrived over the channel.

### The crossing

```text
UI thread                       tokio runtime
-----------                     -------------
view dispatches      ──▶ port implementation
                                    │  network / disk / database
                                    ▼
                              bounded channel  ──▶  UI thread
                                    │  CancellationToken on the way back
                                    ▼
                              view-model applies the result
```

- The channel is **bounded**. An unbounded queue between the runtime and
  the UI thread is a memory leak with extra steps.
- The request carries a **cancellation token**. A cancelled request leaves
  no partial state behind — the view-model never applies a result for a
  request the user has already abandoned.
- `cx.spawn` is bounded by the entity that owns it: the future is dropped
  when the entity is dropped. A spawn that must outlive its owner needs a
  different mechanism, and that is a design decision, not an accident.

## Typed actions and the keymap

A key sequence binds to a **registered action**, never to a raw key-code
branch inside a render:

```rust
actions! {
    #[derive(Clone, PartialEq, Debug)]
    struct RefreshProjects;
}
```

- The action carries its data (the selected row, the target id), so one
  action serves every trigger.
- The handler lives in one place and calls a view-model command.
- The menu item, the context-menu entry and the keyboard shortcut all
  dispatch the **same** action, so they cannot drift apart.
- The handler is quick: it forwards and returns.

## The window lifecycle

- One main window, plus secondary windows for the flows that need them.
- The single-instance lock is taken before the window opens, so a second
  launch forwards its arguments (a deep link) to the running instance
  instead of starting a second process.
- The window bounds are persisted through the platform adapter, never
  directly to a file.
