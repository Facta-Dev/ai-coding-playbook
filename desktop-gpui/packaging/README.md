# packaging/ — the per-OS installer definitions

Templates and scripts only. The actual artifacts are produced in the release
CI job on the matching runner: a Windows MSI must be built on Windows, a
macOS DMG must be signed and notarized on macOS, and a Linux package must be
built on the target distribution.

```text
packaging/
  render.sh               the one place the tokens are substituted
  windows/
    wix/Product.wxs        the WiX MSI installer definition
    winget/manifest.yaml    the WinGet manifest template
    scoop/app.json          the Scoop manifest template
    signing/                the Authenticode signing script
  macos/
    Info.plist.template    the bundle id, the URL schemes, the minimum
                           system version, the metadata
    Entitlements.plist     the hardened-runtime entitlements (the minimal
                           required set)
    dmg/build-dmg.sh       the DMG creation and layout script
    pkg/build-pkg.sh       the .pkg installer build script
    signing/               the codesign, notarytool and stapler script
  linux/
    deb/      the DEBIAN/control, the postinst/prerm, the desktop entry
    rpm/      the RPM spec file and the packaging script
    flatpak/  the flatpak manifest and the permissions
    appimage/ the AppImage packaging and the desktop integration
    policy/   a sample /etc/<app>/policy.json
```

## The tokens

The templates carry `__APP__`, `__SCOPE__`, `__BUNDLE_ID__`, `__VERSION__`,
`__SHA256__` and `__UPGRADE_CODE__`. `packaging/render.sh` is the ONE place
they are substituted; `scripts/rename.sh` does not touch them, because the
XML and JSON escaping of the placeholder would not survive a plain text
pass, and the version changes on every release anyway.

`__APP__` is the product token — the same string as the renamed `[[bin]]`
name in `crates/gpui_app/Cargo.toml`. That is what keeps the deep-link
scheme and the executable name from drifting.

## The rules

- **Every channel verifies.** The MSI, the DMG, the deb, the rpm, the
  AppImage and the flatpak all verify a checksum or a signature. No channel
  installs from a bare URL.
- **The version lives in one place.** It is the workspace `Cargo.toml`
  `version`; the templates read it, they do not carry their own.
- **The bundle id and the URL scheme are the same string.** The deep-link
  registration in `crates/platform` and the `Info.plist` URL scheme must
  agree, or the deep link silently never fires.
- **Signing happens before publication.** The key comes from the CI secret
  store and never lands on a developer's disk — see
  `scripts/sign-artifacts.sh`.
- **A running binary is never replaced in place.** The MSI stops the
  process before it swaps the binary; the updater stages the new binary and
  swaps it on the next launch.
- **The artifact is reproducible** from the committed lockfile, and it is
  the CI output — never a hand-copied binary.
