# `<app>` — GPUI desktop template

A cross-platform, GPU-accelerated Rust desktop template for
[GPUI](https://github.com/zed-industries/zed): the layered crates, the
versioned contracts, the headless view-model layer, the two-tier gate and
the `.claude` agent/skill/command layer — one kit you instantiate with a
single script.

It implements [`PLAYBOOK_DESKTOP_GPUI.md`](PLAYBOOK_DESKTOP_GPUI.md) and
merges the client-kit machinery of [`../desktop`](../desktop) with the Rust
machinery of [`../rust`](../rust).

## Layout

```text
desktop-gpui/
  Cargo.toml              workspace root: members, lints, release profile
  Cargo.lock              COMMITTED, with the four mandatory pins (ADR-0001)
  rust-toolchain.toml     the pinned toolchain (single source of truth)
  rustfmt.toml            shared rustfmt config
  clippy.toml             clippy MSRV + disallowed methods
  deny.toml               cargo-deny policy (advisories, bans, licenses)
  justfile                the task runner (just ci)
  Makefile                the public gate surface (make ci / evals / verify / ui)
  crates/
    contracts/            the versioned public surface: errors, routes, policy
    core/                 the pure domain layer: ids, session, funnel, outbox
    viewmodels/           the HEADLESS view-model layer: the UiStatus machines
    services/             the outbound adapters: SDK, keyring, SQLite, updater
    platform/             the OS adapters behind common traits
    ui_kit/               the shared GPUI widgets and design tokens
    gpui_app/             the binary: the views, the actions, the router
  evals/                  native contract tests for the .claude layer
  scripts/                the shell gates + the runtime installer
  packaging/              the per-OS installer definitions
  contracts/v1/           the versioned wire schemas
  docs/                   the handbook + the ADRs
  .claude/                agents, skills, commands, schemas, hooks
```

## The dependency rule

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
command dispatch with **no gpui dependency** — that is what makes the
default gate meaningful on a headless CI runner. `services` owns every
effect. `platform` owns the OS boundary. The wall is asserted by
`crates/contracts/tests/architecture.rs`, not only by review.

## The two-tier gate

**The default gate is portable.** It builds and tests only the crates that
need no GPU, no display and no platform dev libraries:

```bash
make ci       # fmt + clippy (-D warnings) + check + tests + contract evals
make evals    # the offline .claude-layer contract tests
make verify   # a throwaway renamed copy in a temp dir, every gate run on it
```

The individual commands:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo check --workspace --all-targets
cargo test --workspace
cargo test --manifest-path evals/Cargo.toml   # offline .claude contract tier

# evals/ is its own workspace, so the two commands above skip it. The gate
# names the package explicitly for fmt and clippy too.
cargo fmt --manifest-path evals/Cargo.toml -- --check
cargo clippy --manifest-path evals/Cargo.toml --all-targets -- -D warnings
cargo deny check advisories bans licenses
bash scripts/verify-template.sh                # exits 0 without mutating the tree
```

**The UI gate is opt-in.** It needs the platform dev libraries and a
GPU-capable machine:

```bash
make ui       # scripts/verify-ui.sh: prereq check, then build + test --features ui
```

Why the split: `cargo tree --workspace --all-features` **does** pull gpui
into the graph, and a single stray `--all-features` in a justfile recipe or
a CI step silently re-breaks the headless gate and adds about seven minutes.
The default recipes therefore never pass it. See
[ADR-0002](docs/adr/0002-two-tier-gate-portable-default-ui-optional.md).

## Platform dependencies

The `ui` feature needs these. On Debian/Ubuntu:

```bash
apt install libxkbcommon-x11-dev libxkbcommon-dev libx11-dev libxcb1-dev \
            libxcb-randr0-dev libxcb-shape0-dev libxcb-xfixes0-dev \
            libfontconfig1-dev libfreetype6-dev libwayland-dev \
            wayland-protocols libvulkan-dev
```

Fedora/RHEL equivalents: `libxkbcommon-x11-devel libxkbcommon-devel
libX11-devel libxcb-devel libfontconfig-devel freetype-devel
wayland-devel vulkan-loader-devel`. macOS: the Xcode command line tools.
Windows: nothing beyond the MSVC tools.

Verify with:

```bash
pkg-config --exists x11 xkbcommon wayland-client fontconfig freetype2 && echo ok
```

`libxkbcommon-x11` needs the **dev** package: the runtime `.so.0` is not
enough, the linker needs the `-dev` symlink. `scripts/install-system-deps.sh`
prints the exact per-distro list and the pkg-config checks.

## How to instantiate

```bash
bash scripts/rename.sh <new-app-slug> <new-org-scope>
cargo build
make ci
```

`rename.sh` substitutes `<app>` / `<APP>` / `<scope>` across the text files
and rewrites the `[[bin]]` name in `crates/gpui_app/Cargo.toml`.

**Crate names stay literal** (`contracts`, `core`, `viewmodels`, `services`,
`platform`, `ui_kit`, `gpui_app`). Cargo rejects `<` and `>` in a package
name, so a placeholder-named workspace would not even parse — the gates
could never run on the template itself. If you want product-prefixed crates,
rename the directories and rewrite the `members` /
`[workspace.dependencies]` paths yourself.

## Out of scope in this slice

The template deliberately does **not** implement:

- **the feature crates** — the domain rules, the SDK and SQLite adapters, the
  views and the view-models beyond the `UiStatus` contract. The crate
  boundaries, the dependency directions and the feature gate are in place;
  the modules land with the feature crates.
- **the packaging artifacts** — the per-OS installers are templates; the
  actual artifacts are produced in the release CI job on the matching runner.
- **the signed update channel** — the manifest format and the verifier are
  specified; the signing key and the feed are not in the repository.

Each is a documented boundary, not an oversight: the gate is green without
them, and each is named in the manifest it belongs to.

## Docs

- [`docs/README.md`](docs/README.md) — the handbook index
- [`docs/adr/0001-gpui-pinned-version-and-lockfile.md`](docs/adr/0001-gpui-pinned-version-and-lockfile.md)
- [`docs/adr/0002-two-tier-gate-portable-default-ui-optional.md`](docs/adr/0002-two-tier-gate-portable-default-ui-optional.md)
- [`docs/adr/0003-headless-ui-tests-over-real-windows.md`](docs/adr/0003-headless-ui-tests-over-real-windows.md)
- [`MEMORY.md`](MEMORY.md) — the durable premises of this kit
