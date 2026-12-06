# 15 — Packaging, signing and updates

The per-OS installers, the signing and notarization, and the signed
self-update.

Playbook: `PLAYBOOK_DESKTOP_GPUI.md` §16.

## The per-OS requirements

### Windows

| Channel | Requirement |
|---------|-------------|
| MSI (WiX) | Per-machine or per-user; the install scope is a choice, not an accident |
| WinGet | The manifest points at the versioned URL and the SHA-256 |
| Scoop | The manifest points at the versioned URL and the SHA-256 |

**A running `.exe` cannot be replaced in place.** The updater stages the
new binary and swaps it on the next launch. A design that overwrites the
running executable is a BLOCK.

### macOS

| Channel | Requirement |
|---------|-------------|
| DMG | Developer ID + the hardened runtime + notarization + the stapled ticket |
| PKG | The same, plus the MDM deployment support for the fleet install |

The `Info.plist` carries the bundle id, the URL schemes (the deep links),
the minimum system version and the metadata. The `Entitlements.plist` is
the **minimal required set** — every entitlement is a capability the app
needs, and an extra one is a review finding.

### Linux

| Channel | Requirement |
|---------|-------------|
| deb | The DEBIAN/control, the postinst/prerm, the desktop entry, the icons |
| rpm | The spec file |
| flatpak | The manifest and the permissions — the sandbox is a permission list, and the list is reviewed |
| AppImage | The packaging and the desktop integration |

The `/etc/<app>/policy.json` sample lives in `packaging/linux/policy/`.

## The signing

| OS | Mechanism |
|----|-----------|
| Windows | Authenticode, via the CI certificate store or the cloud signing service |
| macOS | Developer ID Application, with the hardened runtime, then `notarytool`, then the stapler |
| Linux | The package repository signing key, plus the cosign archive signatures |

**The key never leaves the isolated CI job.** A signing secret on a
developer's machine is a compromise. `scripts/sign-artifacts.sh` reads it
from the CI secret store and never writes it to disk.

Signing happens **before** publication, and the verification happens
**before** the swap — in that order.

## The signed update protocol

```text
the app checks the update channel
  │  the channel (stable / beta / internal) selects the manifest URL
  ▼
the manifest
  │  { version, channel, minSupportedVersion, artifacts: [{ target,
  │    url, sha256, size }] }
  ▼
the signature check
  │  Ed25519 over the manifest's CANONICAL bytes
  ▼
the monotonicity check
  │  version > the running version, and version >= minSupportedVersion
  ▼
the download
  ▼
the hash check
  │  SHA-256 over the downloaded artifact, and the size
  ▼
the staged swap
  │  the new binary is staged next to the current one
  ▼
the swap on the next launch
  │  the previous version is kept until the new one has proven itself
```

The verifier checks in that order and stops at the first failure. An
unsigned manifest, a hash mismatch or an accepted downgrade is rejected
**and reported** — silently ignoring a failed update is its own defect,
because the user then believes they are up to date.

## The rollback

- The previous version is retained after a successful update.
- A failed start after an update rolls back automatically.
- The rollback path is **tested**, not assumed — it is a release
  checklist item.

## The release matrix

The CI release matrix builds the artifact per OS/arch and runs the
`smoke` binary on it. The smoke binary prints its version and exits 0.

**A binary that boots nowhere is a build log, not a release.** The smoke
binary has no required-features, so it builds in the portable graph and
proves the artifact starts on every OS in the matrix.

## The SBOM and the reproducibility

Every release ships an SBOM. The build is reproducible from the committed
lockfile, and the artifact is the CI output — never a hand-copied binary.

The supply-chain gate (`cargo deny` and `cargo audit`) runs on the same
commit. See [12 — Security and supply chain](12-security-and-supply-chain.md).
