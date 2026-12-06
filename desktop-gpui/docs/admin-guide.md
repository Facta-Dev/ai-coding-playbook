# Admin guide

Enterprise deployment: the managed policy, the update channel, the
diagnostics bundle and the air-gapped setup.

## Managed policy

The policy is a file the administrator installs. It is **trusted input, but
still parsed defensively**: a malformed or half-written policy must not
crash the app, and it must never silently unlock a locked setting.

### Where the policy lives

| OS | Path | Format |
|----|------|--------|
| macOS | `/Library/Managed Preferences/<bundle-id>.plist` | plist |
| macOS | `/Library/Application Support/<App>/policy.json` | JSON |
| Windows | `%PROGRAMDATA%\<App>\policy.json` | JSON |
| Windows | `HKLM\SOFTWARE\Policies\<Vendor>\<App>` | registry |
| Linux | `/etc/<app>/policy.json` | JSON |
| Linux | `/etc/<app>/policy.d/*.json` | JSON (one per file) |

### Precedence

Strongest first:

```text
managed policy (locks keys) > environment > user > defaults
```

A **locked** key is locked: the user interface reflects it, the setting is
not overridable, and the effective value is reported with its provenance so
the app can say "your administrator set this" rather than "this is
disabled".

### The keys

The key reference is the `policy.schema.json` in `contracts/v1/`. Each key
carries its type, its default, and whether it may be locked. The
permission catalog is `contracts/v1/permissions.json`.

### The kill switch

The policy carries a kill switch that disables the application entirely —
for a compromised deployment or an incident. It is honoured before the
window opens, and the app says why it did not start.

## Update channels and mirrors

The channel (`stable`, `beta`, `internal`) selects which signed update
manifest the app reads. A mirror is an alternative manifest URL under the
operator's control.

- The manifest is **Ed25519-signed** and the signature is verified before
  anything is downloaded.
- The version must be **monotonic**: a downgrade is rejected and reported.
- The minimum supported version in the manifest is enforced — a client
  below it refuses to run.
- The SHA-256 and the size are checked against the downloaded artifact
  before the swap.

### Air-gapped setup

An air-gapped deployment mirrors the update manifest and the artifacts on
an internal server and points the app at the mirror through the policy. The
manifest is still signed with the release key — an air-gapped setup
mirrors the trust chain, it does not replace it.

## Diagnostics bundle

`--doctor` writes a diagnostics bundle. It contains the app version, the
platform and the display protocol, the GPU and driver, the effective policy
with its provenance, the update channel, the redacted logs, and the crash
counters.

**The bundle is redacted before it leaves the machine.** No token, no
password, no personal identifier, no unredacted request body. The
redaction happens at the boundary — in the telemetry subscriber — not at
each call site.

## The kill switch and the update channel

Both are first-class features, not an afterthought: the administrator
governs the deployment, and the app says what it is doing and why.
