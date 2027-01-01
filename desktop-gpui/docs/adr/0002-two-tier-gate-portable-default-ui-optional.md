# ADR-0002 — Two-tier gate: the default is portable, the UI feature is optional

- **Status:** accepted
- **Date:** 2026
- **Decides:** which crates the default CI gate builds, and how the GPUI
  dependency is gated.

## Context

A GPUI desktop app cannot be built or run on a headless CI runner. The
obstacles are threefold:

1. **The platform dev libraries are missing.** gpui's `test-support` and
   `wayland` features pull `xkbcommon`, whose x11 FFI module carries
   `#[link(name = "xkbcommon-x11")]`. Many boxes have the runtime
   `libxkbcommon-x11.so.0` but not the `-dev` symlink, and the linker
   needs the symlink. A probe link fails with
   `rust-lld: error: unable to find library -lxkbcommon-x11`.
2. **There is no GPU.** The GPU binary LINKS on such a box but PANICS at
   runtime — the device initialization fails at start-up.
3. **The build is slow.** A bare `cargo check` on the gpui dependency takes
   about seven minutes, and the target directory reaches several gigabytes.

The acceptance criterion for the default gate is that it must be green on a
headless box with no GPU, no display and no root.

## Evidence

**Verified on this box:**

- `cargo tree --workspace` (no feature flag) contains **no** `gpui` crate.
- `cargo tree -p ui_kit --features ui` contains `gpui v0.2.2`.
- `cargo tree --workspace --all-features` **does** contain `gpui v0.2.2`.

That last line is the trap. `--all-features` is a single flag that silently
re-breaks the headless gate and adds about seven minutes to every run. A
stray `--all-features` in a justfile recipe, a Makefile target or a CI step
is enough.

## Options considered

1. **Everything behind one default-on feature.** Rejected: the default
   graph would always contain gpui, and the default gate could never run
   headless.

2. **Two separate workspaces** (one portable, one GPUI). Rejected: two
   lockfiles, two sets of manifests, and the crate graph drifts between
   them.

3. **A non-default `ui` feature on the crate that owns gpui.** Chosen.

## Decision

- `gpui` is an **optional dependency of `crates/ui_kit`**, behind a
  non-default feature:

  ```toml
  [features]
  default = []
  ui      = ["dep:gpui"]
  ```

- The **workspace** entry for gpui stays non-optional, because cargo
  rejects an optional workspace dependency:

  ```toml
  gpui = { version = "=0.2.2", default-features = false,
           features = ["font-kit", "wayland", "test-support"] }
  ```

- `crates/gpui_app` forwards the feature:
  `ui = ["ui_kit/ui"]`, and its main binary carries
  `required-features = ["ui"]` so the default gate never links a GPU
  binary. Its `smoke` binary has **no** required-features, so it builds in
  the default gate and the three-OS release matrix can prove the shipped
  artifact starts.

- **The default recipes never pass `--all-features`.** The `ui` recipes
  (`just ui-build`, `just ui-test`) and the UI CI job are the only places
  the flag appears.

- The UI gate lives in its own script, `scripts/verify-ui.sh`, which
  checks the prerequisites and **skips with exit 0** when they are
  absent, so it never blocks a headless runner.

## Consequences

- The default gate is green on a headless, GPU-less, root-less box, and
  it stays fast: the portable graph is small.
- The presentation contract is still proven, because the `UiStatus` state
  machines live in `crates/viewmodels` with **no gpui dependency**. The
  headless view-model tests cover every state transition.
- The GPUI behaviour that only the GPUI tier can prove — the render tree,
  the focus order, the action dispatch — is verified by the `#[gpui::test]`
  harness (ADR-0003) and by the UI CI job on a machine with the platform
  libraries.
- The `smoke` binary is the CI proof that the shipped artifact starts on
  each OS/arch. A binary that boots nowhere is a build log, not a release.

## Revisit trigger

Re-open this ADR when:

- The CI runners gain the platform dev libraries AND a GPU — the two tiers
  can then merge, and the default gate can enable the `ui` feature.
- gpui stabilises its API and the feature gate stops being load-bearing.
- The portable crates grow a dependency that needs the GPU anyway — the
  split is then a lie and must be re-drawn.
