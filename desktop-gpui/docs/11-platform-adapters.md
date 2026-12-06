# 11 — Platform adapters

The per-OS adapters, and the rule that keeps them confined.

Playbook: `PLAYBOOK_DESKTOP_GPUI.md` §12.

## The traits

`crates/platform/src/traits.rs` declares what the portable layers need:

| Trait | Provides |
|-------|----------|
| `PlatformPaths` | the config, the data, the cache, the logs and the runtime directories |
| `PlatformShell` | opening a URL or a file with the OS handler |
| `PlatformNotifications` | the system notification |
| `PlatformTray` | the tray icon and its menu |

The trait signatures never grow an OS-specific parameter. If a trait needs
to know the OS, the trait is wrong — fix the trait, not the branch.

## The confinement rule

**`#[cfg(target_os = ...)]` lives in `crates/platform` and in the packaging
and CI scripts. Nowhere else.** That is core invariant #9, and it is
asserted by the architecture test.

A `cfg` in a view, a view-model or a service is a drift defect: it means
the behaviour has leaked out of the adapter and the portable layer is no
longer portable. The consequence is concrete — the portable crates stop
compiling for every other OS, and the default gate on Linux stops
covering the macOS and the Windows code.

The traits themselves are portable, so `crates/platform` compiles on a
headless box. Only the per-OS bodies are conditional.

## The per-OS implementations

```text
crates/platform/src/
  traits.rs
  macos/
    paths.rs          ~/Library/Application Support, Caches, Logs,
                      Managed Preferences
    keyring.rs        the Keychain
    notifications.rs  the notification centre and the deep-link registration
    policy_plist.rs   the managed-preferences reader
  linux/
    paths.rs          the XDG Base Directory spec, /etc/<app>/policy.json
    desktop.rs        the X11/Wayland detection, the .desktop autostart,
                      the MIME deep links
    notifications.rs  the D-Bus / desktop notifications
  windows/
    paths.rs          the Known Folders (%APPDATA%, %LOCALAPPDATA%,
                      %PROGRAMDATA%)
    registry_policy.rs  the HKLM/HKCU policy reader and the ADMX mapping
    process_and_swap.rs the staged binary replacement
    notifications.rs  the AppUserModelID and the Windows notifications
```

## The paths, per OS

| Purpose | macOS | Linux | Windows |
|---------|-------|-------|---------|
| config | `~/Library/Application Support/<App>/` | `$XDG_CONFIG_HOME/<app>/` | `%APPDATA%\<App>\` |
| data | `~/Library/Application Support/<App>/data/` | `$XDG_DATA_HOME/<app>/` | `%LOCALAPPDATA%\<App>\data\` |
| cache | `~/Library/Caches/<App>/` | `$XDG_CACHE_HOME/<app>/` | `%LOCALAPPDATA%\<App>\Cache\` |
| logs | `~/Library/Logs/<App>/` | `$XDG_STATE_HOME/<app>/log/` | `%LOCALAPPDATA%\<App>\Logs\` |
| policy | `/Library/Managed Preferences/` | `/etc/<app>/policy.json` | `%PROGRAMDATA%\<App>\` + the registry |

The platform adapter owns these. Nothing else builds a path.

## The policy reader

Three sources, strongest first: the OS policy (the managed preferences, the
registry, `/etc/<app>/policy.json`), then the environment, then the user
settings, then the defaults. The reader returns the effective settings with
their provenance and the `locked_by_policy` flag, so the app can say "your
administrator set this".

The OS policy is **trusted input, but parsed defensively**: a malformed or
half-written policy must not crash the app, and it must never silently
unlock a locked setting.

## The deep-link registration

The registration must agree with what the packaging produces:

- macOS — the `CFBundleURLTypes` in the `Info.plist`,
- Windows — the registry entry under the app's HKCU,
- Linux — the `MimeType=` line in the `.desktop` file.

The scheme and the host string are the same string in all three. A
mismatch means the deep link silently never fires — which is exactly the
kind of defect that survives a code review and fails in the field.

## The process and swap (Windows)

**A running `.exe` cannot be replaced in place.** The updater stages the
new binary next to the current one and swaps on the next launch. The
Windows adapter owns the swap; the updater service does not know about
Windows.
