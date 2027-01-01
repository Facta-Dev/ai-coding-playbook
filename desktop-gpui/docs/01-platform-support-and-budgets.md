# 01 — Platform support and budgets

The OS/arch matrix, the hardware profiles, and the performance budgets the
build must hit.

Playbook: `PLAYBOOK_DESKTOP_GPUI.md` §3.

## The platform matrix

| OS | Arch | Display | Rendering | Notes |
|----|------|---------|-----------|-------|
| macOS | aarch64, x86_64 | Quartz | Metal | The most mature environment |
| Windows | x86_64, aarch64 | Win32 | DirectX / wgpu | 64-bit only |
| Linux | x86_64, aarch64 | X11, Wayland | wgpu (Vulkan) | Both protocols tested |

The per-release support status — full, beta, unsupported — lives in the
[support matrix](support-matrix.md), and it is updated at every release.

### What each OS costs

**macOS.** Metal and `font-kit` with CoreText. The hardened runtime and the
notarization are mandatory for a distributed build; the entitlements are the
minimal set. The bundle id and the URL scheme must be the same string the
deep-link registration uses, or the deep link never fires.

**Windows.** Win32 with DirectX or wgpu, DirectWrite for text, IME for
input. The MSI is built on Windows. **A running `.exe` cannot be replaced
in place** — the updater stages the new binary and swaps it on the next
launch.

**Linux.** Two display protocols, so a bug report must say which one it
was on. The Vulkan device initialisation fails on a box without a working
driver: the binary links, and then it panics at start-up. The software
rasterizer path (`GPUI_DISABLE_GPU=1`) is the supported fallback.

## The platform dev libraries

The `ui` feature needs them; the default gate does not. See
[ADR-0002](adr/0002-two-tier-gate-portable-default-ui-optional.md).

```bash
# Debian / Ubuntu
sudo apt-get install -y \
  libxkbcommon-x11-dev libxkbcommon-dev libx11-dev libxcb1-dev \
  libxcb-randr0-dev libxcb-shape0-dev libxcb-xfixes0-dev \
  libfontconfig1-dev libfreetype6-dev libwayland-dev wayland-protocols \
  libvulkan-dev

# Fedora / RHEL
sudo dnf install -y \
  libxkbcommon-x11-devel libxkbcommon-devel libX11-devel libxcb-devel \
  libfontconfig-devel freetype-devel wayland-devel vulkan-loader-devel \
  vulkan-headers
```

macOS: the Xcode command line tools. Windows: nothing beyond the MSVC
tools.

`scripts/install-system-deps.sh` prints the list and runs the pkg-config
verification.

**The `-dev` package is the one that bites.** `libxkbcommon-x11.so.0` is
often present while the `-dev` symlink is not, and the linker needs the
symlink:

```text
rust-lld: error: unable to find library -lxkbcommon-x11
```

Verify with:

```bash
pkg-config --exists x11 xkbcommon xkbcommon-x11 wayland-client fontconfig freetype2 \
  && echo "all present"
```

## The hardware profiles and the budgets

| Profile | Target | Startup | Idle memory | List with 10k rows |
|---------|--------|---------|-------------|---------------------|
| Minimum | 4-core CPU, 8 GB RAM, integrated graphics | < 2.0 s | < 350 MB | < 150 ms to first paint |
| Standard | 6-core CPU, 16 GB RAM, discrete GPU | < 1.2 s | < 250 MB | < 80 ms to first paint |
| Enterprise | managed fleet, no discrete GPU | < 2.5 s | < 400 MB | < 200 ms to first paint |

The budgets are:

- **Startup** — the window is up and interactive. The `--version`,
  `--help` and `--doctor` fast paths never open a window, so they are
  excluded from the startup budget.
- **Idle memory** — the resident set with one surface open and no traffic.
- **First paint** — the time from the action to the first frame with real
  content, not a spinner.
- **Frame time** — 16.7 ms for 60 fps. A frame that misses it is a
  dropped frame; a run of them is a stall the watchdog catches.

## The startup budget and the import graph

A heavy import at startup is a budget regression, not a style nit. The
composition root keeps the fast path clean: the CLI flags are answered
before `Application::new()`, and the view modules are imported lazily.

This is why the crate graph splits the way it does: `contracts`, `core` and
`viewmodels` have no gpui dependency at all, so the portable binary starts
without pulling the GPU stack in.

## The safe-mode budget

A box with no working Vulkan device is a **supported** configuration, not
an unsupported one. The safe-mode boot must stay under the startup budget
too — the software rasterizer is slower, but it must not hang. The watchdog
detects a main-thread stall and the crash-loop guard boots into the
safe-mode path. See
[14 — Observability and GPU safe mode](14-observability-and-gpu-safe-mode.md).
