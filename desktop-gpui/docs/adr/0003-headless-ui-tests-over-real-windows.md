# ADR-0003 — UI tests use the headless gpui harness, not real windows

- **Status:** accepted
- **Date:** 2026
- **Decides:** how the UI layer is tested.

## Context

A desktop app's UI is the part that is hardest to test and easiest to get
wrong. The obvious approach — open a real window and look at it — has three
problems on a CI runner:

1. **There is no display.** A headless box has neither `DISPLAY` nor
   `WAYLAND_DISPLAY`, and the GPU binary links but panics at runtime
   because the Vulkan device initialization fails.
2. **A real window is not deterministic.** Its size, the available fonts,
   the compositor and the screen refresh all vary between machines, so a
   screenshot assertion is a flaky assertion.
3. **It cannot run in the default gate.** The default gate must be green on
   a headless box with no GPU, no display and no root (ADR-0002), so a test
   that needs a window cannot be in it.

gpui 0.2.2 ships a first-class headless test harness:

- `#[gpui::test]` — the macro, from `gpui-macros` 0.2.2.
- `TestAppContext` — from `gpui-0.2.2/src/app/test_context.rs`, re-exported
  through `pub use app::*`.

Both are behind the `test-support` feature.

## Evidence

**Verified on a headless box** with no `DISPLAY`, no `WAYLAND_DISPLAY` and
no GPU, a probe test using `cx.new(|_| Probe)`, `cx.read(|app| ...)` and
`cx.windows()` compiled, linked and reported "1 passed; 0 failed".

## Options considered

1. **Real windows under Xvfb.** Rejected: it needs a virtual display, the
   platform libraries and a software GL stack on every runner, and the
   assertions are still not deterministic across machines.

2. **Real windows on a dedicated runner.** Rejected as the primary tier:
   it is slow, it is not available on every commit, and it cannot catch the
   class of defect that a state-machine test catches — a view that forgets
   the `Empty` state.

3. **The headless gpui harness.** Chosen.

4. **No UI tests at all; test only the view-models.** Rejected as the
   complete answer: it leaves the gpui-specific behaviour — the render
   tree, the focus order, the action dispatch — unverified. It is,
   however, the right choice for the DEFAULT tier, and the kit uses exactly
   that split.

## Decision

- **The default gate tests the view-models, not the views.**
  `crates/viewmodels` has no gpui dependency, so the whole presentation
  contract — every `UiStatus` state, every transition — is covered in the
  default gate with no display and no GPU.

- **The gpui harness is used where the behaviour is genuinely about gpui.**
  `crates/ui_kit/tests/gpui_headless.rs` uses `#[gpui::test]` with
  `TestAppContext` to cover the render tree, the focus order and the action
  dispatch. It runs under the `ui` feature.

- **The harness needs the `test-support` feature.** The `ui` feature
  enables it on the workspace `gpui` entry.

- **A real window still has to cover something**, on a desktop machine: the
  actual pixels, the font rendering, the native window chrome, the OS
  integration (the tray, the notifications, the deep-link activation). That
  is a manual or dedicated-machine check, not a CI gate, and the kit says
  so rather than pretending a headless test covers it.

## Consequences

- The default gate stays fast and headless, and it still proves the
  presentation contract — the part that actually breaks.
- The gpui-specific tier runs on the UI CI job, which has the platform
  libraries. It is opt-in, like the rest of the `ui` tier.
- The boundary is explicit: what a headless test covers and what only a
  real window covers are both written down, so a gap is a known gap rather
  than an assumed one.
- The `UiStatus` enum stays **portable** — it lives in
  `crates/ui_kit/src/ui_status.rs` with no gpui import precisely so that
  the default tier can test it.

## Revisit trigger

Re-open this ADR when:

- gpui stabilises its test API, or the `test-support` feature changes
  shape.
- The harness gains the ability to render to an image buffer — a
  screenshot tier may then be worth adding.
- The `ui` feature stops being opt-in (ADR-0002 is revisited), which would
  move the harness into the default gate.
