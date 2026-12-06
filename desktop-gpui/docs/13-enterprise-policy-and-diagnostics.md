# 13 — Enterprise policy and diagnostics

The managed policy, the kill switch, the diagnostics bundle, and the audit
trail.

Playbook: `PLAYBOOK_DESKTOP_GPUI.md` §14.

## The managed policy

An administrator can govern the deployment. The policy is a file the
administrator installs; the app reads it, applies it, and reports what it
did.

### The precedence

Strongest first:

```text
managed policy (locks keys) > environment > user > defaults
```

A **locked** key is locked. The user interface reflects it, the setting
is not overridable, and the effective value carries its provenance so the
app can say "your administrator set this" rather than "this is disabled".

### The sources, per OS

| OS | Path | Format |
|----|------|--------|
| macOS | `/Library/Managed Preferences/<bundle-id>.plist` | plist |
| macOS | `/Library/Application Support/<App>/policy.json` | JSON |
| Windows | `%PROGRAMDATA%\<App>\policy.json` | JSON |
| Windows | `HKLM\SOFTWARE\Policies\<Vendor>\<App>` | registry |
| Linux | `/etc/<app>/policy.json` | JSON |
| Linux | `/etc/<app>/policy.d/*.json` | JSON, one per file |

See the [admin guide](admin-guide.md) for the operational walkthrough.

### The parsing is defensive

The OS policy is trusted input, but a file can be malformed, truncated by
a half-written update, or hand-edited. The reader must:

- not crash on a malformed policy,
- not silently unlock a locked setting when a key is unreadable,
- report the effective policy and its provenance.

### The keys

The key reference is `contracts/v1/policy.schema.json`. Each key carries
its type, its default, and whether it may be locked.

## The kill switch

The policy carries a kill switch that disables the application entirely —
for a compromised deployment or an active incident.

- It is honoured **before** the window opens: the app never shows a
  surface it was told not to show.
- The reason is reported. A silent exit looks like a crash; an app that
  says "your administrator disabled this installation" is diagnosable.
- The kill switch is server-side too. A client-side kill switch can be
  bypassed by patching the binary; the server-side one cannot.

## The diagnostics bundle

`--doctor` writes a bundle containing:

- the app version, the build and the commit,
- the platform, the arch and the display protocol (X11 or Wayland),
- the GPU, the driver and whether the app booted in the software
  rasterizer,
- the effective policy with its provenance and the locked keys,
- the update channel, the mirror and the last successful check,
- the redacted logs and the crash counters.

**The bundle is redacted before it leaves the machine.** No token, no
password, no personal identifier, no unredacted request body. The
redaction happens at the boundary — in the telemetry subscriber — so a
bundle can be attached to a ticket without a second review.

The bundle is a ZIP with a manifest listing its contents and their
checksums, so the recipient can tell what is in it.

## The audit trail

The audit trail records the actions that matter for an enterprise
deployment:

- the sign-in and the sign-out, with the method and the identity,
- the permission and the policy decisions (what was allowed, what was
  refused and why),
- the update applications, with the version and the signature result,
- the diagnostic bundle generation.

The trail is **redacted** on the same rules as everything else, and it is
local by default: it lives in the app's log directory and is uploaded only
when the policy says so.

## The policy and the permissions are different

A managed-policy lock and a missing permission produce different UI:

- `PolicyBlocked` — the administrator set it. The user asks the
  administrator.
- `Forbidden` — the user is not allowed. The user asks for access.

The client must not blur them. The user needs to know which conversation
they are about to have.
