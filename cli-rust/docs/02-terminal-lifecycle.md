# 02 — Terminal Lifecycle

How the CLI owns, and gives back, the terminal.

## The current state of this slice

The **interactive TUI is out of the first slice.** There is no raw mode, no
alternate screen and no cursor hiding yet, so there is nothing to restore.

That has one consequence worth stating plainly: the exit codes `130`
(SIGINT) and `143` (SIGTERM) are **defined in the contract table but not
produced by a handler in this slice**. The table reserves them so a later
TUI has a stable home for them.

The terminal guarantees that *do* hold today are narrower and real:

1. the **no-prompt-when-not-a-TTY** rule;
2. the **sanitizer**: untrusted text is stripped of every control sequence
   before it is written;
3. the **stream split**: stdout data, stderr diagnostics.

## What the TUI will need

When the TUI lands, it will need a `TerminalGuard`: a `Drop` impl plus an
explicit `restore()` that resets everything the TUI changed — raw mode,
the alternate screen, cursor visibility, mouse capture, bracketed paste,
enhanced key flags and synchronized output.

The rule that makes this safe: **acquire everything, then register the
restore**. A panic between two acquisitions must not leave the terminal in
raw mode. The guard is installed first and each capability is acquired
inside it.

```text
acquire raw mode       \
acquire alt screen      |
acquire mouse capture   >  one guard, one restore
acquire bracketed paste /
```

## Signals

| Signal | Meaning | The documented exit code |
| --- | --- | --- |
| `SIGINT` (Ctrl+C) | the user interrupted | `130` |
| `SIGTERM` | the supervisor stopped the process | `143` |
| `SIGHUP` | the terminal went away | the process dies with the terminal |
| `SIGWINCH` | the window resized | *not on Windows* |

The release profile uses `panic = "abort`, so a panic in a shipped binary
aborts rather than unwinding — the guard's `Drop` still runs for an abort in
practice on the common platforms, but the design must not rely on it.

## Negotiation

Terminal capabilities (size, colour depth, synchronized output, the kitty
keyboard protocol, OSC 8 hyperlinks, OSC 11 background detection) are
**detected with a short timeout, then used, then fallen back from cleanly**.
Never query a terminal that is not a TTY. The results are cached, and
`MYAPP_TERMINAL_CAPS` overrides them for a scripted run.

## Accessibility

`--accessible` / `MYAPP_ACCESSIBLE=1` disables spinners and animations,
keeps the output linear, uses descriptive labels instead of ambiguous
glyphs, and falls back to ASCII when the locale or the terminal lacks
Unicode width support.
