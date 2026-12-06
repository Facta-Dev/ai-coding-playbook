---
name: "platform-port"
description: "Ports a <app> desktop behaviour to another OS - the cfg(target_os) branch, the path semantics, the keyring, the notifications and the deep-link registration - with the portable trait unchanged and the gate still green on every platform."
division: client
---

# `<app>` platform-port skill

> Reusable workflow for making one behaviour work on a second operating
> system. An agent invokes this skill; the requester supplies the target OS,
> the skill supplies the trait discipline, the `cfg` confinement and the
> per-OS verification.

## When to Activate

Activate this skill when the request is to support a behaviour on another OS:
the config or cache path, the secret store, the desktop notifications, the
deep-link registration, the autostart entry or the tray icon.

Do NOT activate this skill when:

- The change is platform-independent - it belongs in `crates/core/` or
  `crates/services/` with no `cfg` at all.
- The request is a bug fix in an existing OS adapter (fix it in place).
- The change is a packaging or installer difference - use the packaging
  skill for that.

## Core Principles

- **The trait is the port; the OS is the adapter.** The portable layer
  declares what it needs (`PlatformPaths`, `PlatformShell`,
  `PlatformNotifications`, `PlatformTray`) and `crates/platform` implements
  it per OS. The trait signature never grows an OS-specific parameter.
- **`cfg(target_os)` is confined to `crates/platform`.** That is core
  invariant #9. A `cfg` in a view, a view-model or a service is a drift
  defect, and the architecture test should catch it.
- **The behaviour is the same on every OS.** The path layout differs; the
  meaning does not. If the semantics differ, the trait is wrong - fix the
  trait, not the branch.
- **The secrets go to the OS store.** macOS Keychain, the Linux Secret
  Service, the Windows Credential Manager. A fallback to a file is a
  degraded mode that is REPORTED, never silent.
- **The verification runs on the target OS.** A port that was only checked
  by reading the code has not been ported.

## Rules

- No `#[cfg(target_os = ...)]` outside `crates/platform` and the packaging
  scripts.
- The trait in `crates/platform/src/traits.rs` is unchanged by the port; if
  it must change, that is an architect decision, not a port.
- The paths follow the platform convention: the XDG Base Directory spec on
  Linux, `~/Library/Application Support` on macOS, the Known Folders on
  Windows.
- The keyring adapter reports its capability; a platform without a secret
  store degrades loudly rather than writing a token to a file.
- The deep-link registration matches the scheme and the bundle id the
  packaging produces.
- The port ships with the per-OS CI lane green and the portable crates
  unchanged.

## Research References

| Claim | Source | Year | Link |
|-------|--------|------|------|
| The platform adapter boundary and the per-OS modules | `PLAYBOOK_DESKTOP_GPUI.md` §12 | - | `PLAYBOOK_DESKTOP_GPUI.md` |
| The per-OS path, keyring and notification requirements | `PLAYBOOK_DESKTOP_GPUI.md` §12.1-§12.3 | - | `PLAYBOOK_DESKTOP_GPUI.md` |
| Core invariant #9 (the `cfg` confinement) | `PLAYBOOK_DESKTOP_GPUI.md` §1.2 | - | `PLAYBOOK_DESKTOP_GPUI.md` |
| The secret-storage rules | `PLAYBOOK_SECURITY.md` | - | `PLAYBOOK_SECURITY.md` |

## Output Format

```
Port: <behaviour> — target: <OS>
Trait:  <the trait and whether it changed>
Adapter: crates/platform/src/<os>/<file>.rs — <what it does>
Paths:   <the concrete directories on this OS>
Secrets: <the OS store, or the reported degraded mode>
Deep links: <the scheme and the registration>
Cfg check: <the grep result proving no cfg outside crates/platform>
Gates:
  cargo fmt --all -- --check → <result>
  cargo clippy --workspace --all-targets -- -D warnings → <result>
  cargo test --workspace → <result>
  <the target-OS CI lane> → <result>
Open: <anything left>
```
