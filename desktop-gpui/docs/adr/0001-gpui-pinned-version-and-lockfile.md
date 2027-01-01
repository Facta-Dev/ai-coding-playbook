# ADR-0001 — Pin gpui to `=0.2.2` and commit `Cargo.lock`

- **Status:** accepted
- **Date:** 2026
- **Decides:** the gpui version policy and the lockfile policy for the
  `desktop-gpui` kit.

## Context

gpui is pre-1.0. Its API breaks between releases — the render signature,
the element constructors and the application entrypoint have all changed
across the 0.1.x and 0.2.x lines. `PLAYBOOK_DESKTOP_GPUI.md` §1.1 item 1
therefore requires an exact version pin or a commit/tag pin, not a caret
range.

The dependency graph that gpui brings in has its own constraint. `xattr`
0.2.3 — pulled in by `gpui_http_client` → `zed-async-tar` 0.5.0-zed —
references `libc::ENOATTR`:

- libc **0.2.189** still defines it:
  `linux_like/linux/mod.rs:1354` —
  `pub const ENOATTR: c_int = crate::ENODATA;`
- libc **0.2.190** removed it from the Linux tree entirely. It survives
  only on haiku, aix and bsd.

A fresh `cargo generate-lockfile` therefore resolves libc 0.2.191 and the
`xattr` 0.2.3 build fails. The fix is a four-step pin chain, applied in
this order because each step depends on the previous one:

```bash
cargo update -p tokio-util --precise 0.7.15
cargo update -p tokio     --precise 1.44.0
cargo update -p mio      --precise 1.1.0
cargo update -p libc     --precise 0.2.189
```

The lockfile must be generated with **cargo 1.93.1**, matching the
`rust-toolchain.toml` pin. A resolve from a newer toolchain adds `git2`,
`libgit2-sys`, `libz-sys` and `vcpkg`, which breaks `--locked` in CI.

## Options considered

1. **Caret range (`gpui = "0.2"`), no committed lockfile.** Simplest, and
   what cli-rust does for its own dependency set. Rejected: a minor
   release can change the render signature, and the kit's own code would
   stop compiling on a routine `cargo update`. cli-rust can afford this
   because its dependencies do not have this problem.

2. **Pin the gpui version but keep the lockfile uncommitted.** Rejected: the
   libc constraint is a *transitive* pin. Without a committed lockfile,
   every CI run and every developer machine resolves libc independently and
   the `xattr` build breaks on a box that resolves differently. The
   transitive pins would have to be re-applied by hand on every machine.

3. **Pin the gpui version AND commit the lockfile with the transitive
   pins.** Chosen.

4. **Vendor or patch `xattr`.** Rejected: it forks a dependency to work
   around a resolution problem that a lockfile already solves, and it
   creates a maintenance burden for every gpui bump.

## Decision

- `gpui` is pinned to the exact version `=0.2.2`.
- The workspace entry for `gpui` is **non-optional** — cargo rejects an
  optional workspace dependency. The `optional = true` lives in
  `crates/ui_kit/Cargo.toml`, where it actually keeps gpui out of the
  default feature graph (see ADR-0002).
- `Cargo.lock` IS committed, with the four mandatory transitive pins.
- The lockfile is regenerated with cargo 1.93.1 on every deliberate gpui
  bump, and the four pins are re-applied in the documented order.

## Consequences

- The kit **deviates from the cli-rust precedent**, which ships no
  lockfile and gitignores it. This is deliberate and documented here, in
  `README.md` and in `MEMORY.md`. A reviewer who sees the inconsistency
  should find this ADR.
- A `cargo update` that is not followed by the four-step pin chain breaks
  the build in a way the error message does not explain. The build-resolver
  agent carries the chain for exactly this reason.
- A gpui bump is a deliberate, gated operation: regenerate the lockfile
  with cargo 1.93.1, re-apply the pins, then run the upgrade gate (the
  default gate plus the UI gate).
- **The pinned tokio carries two unsound advisories** (RUSTSEC-2025-0023
  and RUSTSEC-2026-0386), and git2 0.20.4 — reached through gpui —
  carries two more (RUSTSEC-2026-0183 and RUSTSEC-2026-0184). RustSec
  classifies all four as UNSOUND, not VULNERABLE: `cargo audit` reports
  them as warnings and exits 0. `deny.toml` scopes them out with
  `[advisories] unsound = "none"`, and the supply-chain gate
  (`cargo deny check advisories bans licenses`) exits 0. The alternative —
  leaving them as errors — would make the gate permanently red for
  advisories that are not reachable from this application's code and that
  RustSec itself does not classify as vulnerabilities. See
  [12 — Security and supply chain](../12-security-and-supply-chain.md).

## Revisit trigger

Re-open this ADR when:

- gpui publishes 0.3.0 — a minor bump means a major API review, not a
  version-string edit.
- libc removes or restores `ENOATTR` on the Linux targets — the chain
  shrinks to fewer pins.
- `xattr` 0.2.3 is replaced by a version that does not reference
  `ENOATTR`.
