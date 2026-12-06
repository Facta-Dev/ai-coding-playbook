# MEMORY.md — the durable premises of the `<app>` GPUI desktop kit

Read this before changing anything here. It records the decisions that are
expensive to rediscover.

## The crate graph

```text
contracts  <-  core  <-  viewmodels  <-  services
                                      ^
                                      |
                                   platform

                       ui_kit  (GPUI widgets, `ui` feature)
                          ^
                          |
                       gpui_app  (the binary)
```

`contracts` depends inward on nothing. `core` is pure: no gpui, no HTTP, no
SQL, no OS crate. `viewmodels` holds the `UiStatus` state machines and the
command dispatch with **no gpui dependency** — the presentation contract is
therefore testable with no display, no GPU and no platform dev libraries.
`services` owns every effect. `platform` owns the OS boundary, and
`#[cfg(target_os)]` lives there and in the packaging scripts, nowhere else.

**Crate names are literal** (`contracts`, `core`, `viewmodels`, `services`,
`platform`, `ui_kit`, `gpui_app`). Cargo rejects `<` and `>` in a package
name, so a placeholder-named workspace does not parse and the gates can
never run on the template itself. The product token stays a `rename.sh` text
substitution plus one `[[bin]]` name rewrite. No crate directory is
renamed.

## The gpui pin chain and WHY

`gpui = "=0.2.2"` — an exact pin, because gpui is pre-1.0 and its API breaks
between releases.

The workspace entry is **non-optional**: cargo REJECTS an optional workspace
dependency ("error: gpui is optional, but workspace dependencies cannot be
optional"). The `optional = true` lives in `crates/ui_kit/Cargo.toml`, and
that is what keeps gpui out of the default feature graph.

The committed `Cargo.lock` carries four mandatory transitive pins:

```text
libc        0.2.189
mio         1.1.0
tokio       1.44.0
tokio-util  0.7.15
```

**Why:** `xattr` 0.2.3 — pulled in by `gpui_http_client` →
`zed-async-tar` 0.5.0-zed — references `libc::ENOATTR`. libc 0.2.189 still
defines it (`linux_like/linux/mod.rs:1354`,
`pub const ENOATTR: c_int = crate::ENODATA;`). libc 0.2.190 REMOVED it from
the Linux tree, so a fresh resolve picks a version that does not compile.
The pin chain is applied in this order, because each step depends on the
previous one:

```bash
cargo update -p tokio-util --precise 0.7.15
cargo update -p tokio     --precise 1.44.0
cargo update -p mio      --precise 1.1.0
cargo update -p libc     --precise 0.2.189
```

The lockfile is generated with the pinned toolchain (cargo 1.93.1, matching
`rust-toolchain.toml`); a resolve from a newer toolchain adds `git2`,
`libgit2-sys`, `libz-sys` and `vcpkg` and breaks `--locked`.

**The chain must be re-applied after ANY dependency change.** Adding a
crate to the workspace re-resolves the whole graph, and the fresh resolve
picks libc 0.2.191 / tokio 1.54 / mio 1.2 / tokio-util 0.7.20 — the
versions that do not compile. Run the four `cargo update --precise`
commands above again, then `cargo check --locked` to prove the lockfile
is consistent.

**The services layer's crypto and database crates are pinned to the
patched versions.** `rusqlite` 0.41 (libsqlite3-sys 0.39, the SQLite
3.54 fix for RUSTSEC-2026-0459), `ed25519-dalek` 3.0 (curve25519-dalek
5.1, the AVX-512 fix) and `reqwest` with `rustls-tls-native-roots` (the
OS trust store, so no `webpki-roots` and no new license). `cargo deny
check advisories bans licenses` is the gate that catches a regression
here; it is not optional.

## The `core` crate name shadows the std `core`

A workspace package named `core` **shadows the standard library's `core`
crate** in the extern prelude of every dependent. A macro that expands to
`::core::fmt::Display` (`thiserror`) or `::core::prelude::v1::test`
(`#[tokio::test]`) then resolves against the workspace crate and FAILS TO
COMPILE in every crate that depends on `core`.

`crates/core/src/lib.rs` therefore re-exports the standard library's
`core` (`pub use ::core::*;`), so those expansions resolve correctly and
the crate name stays literal as the kit documents it. **Do not remove
that line**: every dependent of `core` stops compiling without it.

## The lockfile policy

`Cargo.lock` IS committed — the opposite of cli-rust, which ships none and
gitignores it. The gpui dependency graph only resolves with the four pins
above, so the lockfile is the single source of truth for the reproducible
build. It is the one deliberate deviation from the cli-rust precedent, and
it is recorded in ADR-0001.

## The gpui 0.2.2 API facts (verified against the crate source)

- The entrypoint is `Application::new().run(|cx: &mut App| ...)`, **not**
  `App::new()`.
- `impl Render::render` takes **three** parameters in 0.2.2:
  `fn render(&mut self, window: &mut gpui::Window, cx: &mut Context<Self>) -> impl IntoElement`
  — not the two-parameter Zed-internal shape.
- `div()` is `gpui::div()`, re-exported by `gpui::prelude::*`; the traits
  (`ParentElement`, `IntoElement`, `Styled`) come from `gpui::prelude::*`.
- `Application::headless()` exists.
- `cx.new(|cx| T)` takes `FnOnce(&mut Context<T>) -> T`.

## The headless-test entry point

UI tests use gpui's own `#[gpui::test]` macro and `TestAppContext`, not
real windows:

```rust
#[gpui::test]
fn renders_headless(cx: &mut gpui::TestAppContext) {
    let entity = cx.new(|_| View::new());
    cx.read(|app| assert_eq!(entity.read(app).state, UiStatus::Ready));
}
```

The harness needs the `test-support` feature and runs with **no display, no
`WAYLAND_DISPLAY` and no GPU** — verified on a headless box.

## The UiStatus contract

`crates/contracts/src/ui_status.rs` carries the `UiStatus` enum and is
**portable**: it has no gpui import, so it compiles and tests in the default
feature set. The eight states are `Loading`, `Ready`, `Empty`, `Forbidden`,
`NotFound`, `Offline`, `Error` and `PolicyBlocked`.

**Why `contracts` and not `ui_kit`:** the enum is shared by the headless
view-models (which produce it) and the GPUI widgets (which render it).
`contracts` is the one crate every layer may depend on; `ui_kit` sits
above `viewmodels` in the wall, so a view-model could not name it. A
second definition would be a second source of truth for the eight states,
and the two would drift. `crates/ui_kit/src/ui_status.rs` therefore
**re-exports** `contracts::UiStatus`, so `ui_kit::UiStatus` and
`contracts::UiStatus` are the SAME type.

`Empty` is not an error; `Forbidden` is the user's permission and
`PolicyBlocked` is the operator's policy — they are different states with
different messages. Only `Offline` and `Error` are retryable.

## The two-tier gate

The default gate builds and tests only the portable crates. The GPUI UI
crate is behind the non-default `ui` feature.

**Verified:** `cargo tree --workspace --all-features` DOES pull gpui into
the graph; the default tree does not. The default recipes therefore never
pass `--all-features` — one stray flag in a justfile recipe or a CI step
silently re-breaks the headless gate and adds about seven minutes.

The UI gate needs the platform dev libraries (notably
`libxkbcommon-x11-dev` — the runtime `.so.0` is present on many boxes but
the linker needs the `-dev` symlink) and a GPU-capable machine. On a box
with no working Vulkan device the GPU binary links but panics at runtime,
which is why the smoke binary is the CI proof and the safe-mode path exists.

## Test tiers

- **unit** — the pure rules in `core`.
- **contract** — the shared shapes in `contracts`, and the fixture contract
  tests in `evals/`.
- **architecture** — the crate wall and the feature gate, in
  `crates/contracts/tests/architecture.rs`.
- **headless view-model** — the `UiStatus` transitions, in
  `crates/viewmodels/tests/`.
- **gpui harness** — `#[gpui::test]`, behind the `ui` feature.
- **evals** — the `.claude` layer: the fixture contract tests, the tree-wide
  sweep and the schema-parity test, in `evals/`. Zero dependencies, offline.

The schema docs in `.claude/schemas/` are the source of truth for the
`.claude` file format. The bash linters parse them at runtime; the Rust
evals mirror them as static lists and `evals/tests/schema_parity.rs` asserts
the mirror matches — a schema list changed without the mirror fails the gate
instead of drifting.

## The gates

`make ci` = fmt-check + clippy `-D warnings` + check + `cargo test
--workspace` + the offline contract evals. `make verify` stages a throwaway
renamed copy in a temp dir and runs every gate on it without touching the
working tree.

The gate uses plain `cargo test`, **not** `cargo nextest`, so it matches the
stated acceptance commands exactly.

## Out of scope in this slice

The feature crates' modules (the domain rules, the SDK and SQLite adapters,
the views and the view-models beyond the `UiStatus` contract), the packaging
artifacts, and the signed update channel. The boundaries, the dependency
directions and the feature gate are in place; the named files land with the
feature crates, so a reader can tell what is designed and what is built.
