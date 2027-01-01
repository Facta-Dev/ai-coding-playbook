# 12 — Security and supply chain

The threat model, the memory-safety rules, and the dependency policy.

Playbook: `PLAYBOOK_DESKTOP_GPUI.md` §13.

## The threat model

A desktop app runs as the logged-in user, on the user's machine, with the
user's credentials. The realistic attackers are:

| Attacker | Reaches | The control |
|----------|---------|-------------|
| A malicious website | the app through a deep link or a redirect | the deep-link allowlist and the strict parse |
| A hostile file | the app through an open or a drop | the path containment check and the schema validation |
| A hostile server | the app through a response | the schema validation and the error mapper |
| A compromised dependency | the app through the build | the cargo-deny policy and the pinned lockfile |
| A hostile colleague | the machine | the OS keyring, the file permissions, the signed update |

The client-side controls are real, and they are not a substitute for
server-side authorisation: **the server authorizes; the client hides.**

## The untrusted inputs

Every one of these passes strict validation before it reaches the domain:

- **Deep links** — a remote command from another process. The strict
  parse, the scheme and host allowlist, the id format and length check,
  the control-character rejection.
- **Dropped and opened files** — the path is resolved and checked to be
  inside the intended root. A symlink, a `..` segment or an absolute path
  in the input defeats a naive prefix check.
- **Clipboard payloads** — validated as any other untrusted input.
- **Server strings** — every string that reaches the UI is validated
  against the shared schema, and rendered as text, never as markup.
- **External URLs** — the SDK client's host allowlist.

## The memory-safety rules

- **`unsafe_code = "forbid"`** in the workspace, inherited by every crate.
  An `unsafe` block, an `extern "C"` boundary or a relaxation of the lint
  is a BLOCK.
- **`transmute` is never the answer.** A safe conversion (`From`,
  `TryFrom`, a typed cast) says what it means; a `transmute` does not.
- **FFI is a decision.** A legitimate `extern "C"` boundary needs an
  architect decision and a `cargo deny` review of the bound crate.
- The clippy MSRV is pinned in `clippy.toml`, so a toolchain bump that
  adds a lint does not turn the whole build red on a technicality.

## The dependency policy

`deny.toml` is the policy, and the `audit` CI job enforces it.

### The licences

The allowed set is the shared one, plus **`NCSA`** — the only licence the
gpui tree adds that the shared set rejects (via `libfuzzer-sys`, reached
through `rav1e` → `ravif` → `image` → `gpui`).

Two licences need **no** entry, because cargo-deny accepts the Apache-2.0
arm of their OR expression: `r-efi`'s `MIT OR Apache-2.0 OR
LGPL-2.1-or-later` and `self_cell`'s `Apache-2.0 OR GPL-2.0-only`.

### The advisories

`[advisories] unmaintained = "workspace"`. gpui pulls eleven unmaintained
crates (`async-std`, `paste`, `pin-utils`, `proc-macro-error2`,
`rustls-pemfile`, `rustybuzz`, `ttf-parser`, `zbus_names`, `zvariant`,
`zvariant_derive`, `instant`). The `workspace` scope applies the advisory
to the crates this project owns instead of the transitive tree.

`[advisories] unsound = "none"`, for the same reason. tokio 1.44.0 (a
mandatory pin — see ADR-0001) carries RUSTSEC-2025-0023 and
RUSTSEC-2026-0386, and git2 0.20.4 (through gpui) carries
RUSTSEC-2026-0183 and RUSTSEC-2026-0184. RustSec classifies all four as
**unsound**, not **vulnerable**: `cargo audit` reports them as warnings and
exits 0. `cargo deny check advisories bans licenses` exits 0 with them
scoped out.

The setting is `"none"` rather than `"workspace"` on purpose: cargo-deny
versions before the fix for PR#839 emit transitive unsound advisories even
when the scope says "workspace", so the narrower setting does not silence
them on the versions in the CI image. `"none"` gives the same result on
every version, and nothing is lost — the project's own crates are local
path crates and are never in the advisory database.

A real advisory is a different matter: each one needs an entry in
`ignore` with the id **and** the reason, and the entry is removed the
moment a fix ships.

### The pins

The lockfile is committed, and it carries the four mandatory transitive
pins — see [ADR-0001](adr/0001-gpui-pinned-version-and-lockfile.md). The
pins are not a supply-chain weakness: they are a *build* constraint, and
the reason (`xattr` references the removed `libc::ENOATTR`) is recorded
there.

## The secrets

- The token lives in the OS keyring. Never in a config file, a log, a
  crash report, a URL or a command line.
- The redaction happens at the boundary — the telemetry subscriber and the
  log formatter — not at each call site.
- The diagnostics bundle is redacted with the same rules.

## The signed update

The update path is the last trust boundary before new code runs on a
fleet. The verifier checks, in order:

1. the **signature** over the manifest's canonical bytes,
2. the **hash** over the downloaded artifact,
3. the **monotonicity** of the version.

Then it stages the swap, keeps the previous version, and rolls back on
failure. An unsigned artifact, a hash mismatch or an accepted downgrade is
a **critical** finding, every time.

## The reporting path

The security review path is a dedicated agent — the platform-boundary
reviewer — and a dedicated skill. A finding that crosses the OS trust
boundary is reviewed by someone whose job is that boundary, not by the
general code reviewer.
