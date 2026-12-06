# Support matrix

The per-release support table. This is a **product artifact**: it is updated
at every release, and it is never a chat message.

## Platforms

| OS | Arch | Display | Rendering | Packaging | Support |
|----|------|---------|-----------|-----------|---------|
| macOS | aarch64 | Quartz | Metal | DMG, PKG | **Full** |
| macOS | x86_64 | Quartz | Metal | DMG, PKG | **Full** |
| Windows | x86_64 | Win32 | DirectX / wgpu | MSI (WiX), WinGet, Scoop | **Full** |
| Windows | aarch64 | Win32 | DirectX / wgpu | MSI (WiX), WinGet | **Beta** |
| Linux | x86_64 | X11, Wayland | wgpu (Vulkan) | deb, rpm, AppImage, flatpak | **Full** |
| Linux | aarch64 | X11, Wayland | wgpu (Vulkan) | deb, rpm | **Beta** |

## What "full" means

- The release matrix builds the artifact and the `smoke` binary runs on it.
- The default gate is green (fmt, clippy, check, test, contract evals).
- The UI gate is green on a machine with the platform dev libraries.
- The signing and notarization path is exercised, and the update manifest
  verifies.
- The E2E suite runs on a real session.

## What "beta" means

- The release matrix builds the artifact and the `smoke` binary runs.
- The default gate is green.
- The UI gate and the E2E suite are **not** part of the release gate.

## Known constraints

- **Linux needs the `-dev` package.** `libxkbcommon-x11-dev` is required,
  not just the runtime `libxkbcommon-x11.so.0`: the linker needs the
  symlink. See `scripts/install-system-deps.sh`.
- **Linux rendering needs a Vulkan driver.** The binary links without one,
  but the Vulkan device initialization fails at start-up. The software
  rasterizer path (`GPUI_DISABLE_GPU=1`) is the supported fallback — see
  ADR-0003 and the GPU-safe-mode skill.
- **Linux has two display protocols.** X11 and Wayland are both supported
  and both tested; a Linux bug report must say which one it was on.
- **Windows needs the 64-bit target.** The 32-bit build is not supported.

## Release checklist

- [ ] The version in the workspace `Cargo.toml` matches the installer
      metadata
- [ ] The default gate is green on all three OSes
- [ ] The UI gate is green where the platform libraries are available
- [ ] The artifact is signed and notarized per OS
- [ ] The update manifest is signed and its hash and size match the
      artifact
- [ ] This table is updated with the new support status
