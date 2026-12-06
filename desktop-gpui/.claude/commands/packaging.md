---
name: packaging
description: "Delegate to the packaging skill for the <app> GPUI desktop app."
division: client
---

# /packaging

## Delegate

Delegate to the **packaging** skill.

Activate when a `<app>` desktop release is to be built and shipped: the
per-target build, the per-OS installer (MSI, DMG, deb/rpm/AppImage/flatpak),
the signing and notarization, the signed update manifest and the rollback
path. The skill produces the build steps, the
signing steps and the manifest together, so the release is signed, monotonic
and reversible.

Do not activate for a code change that does not touch distribution: a new
screen, a bug fix or a refactor needs no packaging work.
