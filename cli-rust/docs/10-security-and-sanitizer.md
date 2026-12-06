# 10 — Security & the Sanitizer

The trust boundaries of the CLI and what it refuses to do.

## The threat model

| Threat | Mitigation |
| --- | --- |
| **Terminal escape injection** — a server response or a filename carries CSI/OSC sequences that repaint the screen, retitle the window or open a hyperlink | the sanitizer, applied to every untrusted string before it is written |
| **Shell injection** — an untrusted path is interpolated into a command string | argument arrays, never a shell string; per-OS quoting adapters |
| **Secret disclosure** — a token reaches a log, a config file, an argv or a transcript | the keystore; redacted logs; a token-free argv |
| **Untrusted project settings** — a cloned repository sets a hook that runs on first use | workspace trust, keyed by the canonical path |
| **Path traversal** — a config path escapes its directory | containment checks before any filesystem write |
| **Supply chain** — a dependency carries an advisory or a wildcard version | `cargo deny` + `cargo audit` in the `audit` lane |

## The sanitizer

`cli_core::sanitize::sanitize` is the load-bearing defence. It strips:

- **CSI** sequences — `ESC [ … final` (colour, cursor movement, erase);
- **OSC** sequences — `ESC ] … BEL` or `ESC ] … ESC \` (window title, OSC 8
  hyperlinks, OSC 52 clipboard);
- **DCS / APC / PM / SOS** string sequences — `ESC P|X|^|_ … ESC \`;
- any other `ESC` + one byte escape;
- the **C0 controls** other than newline and tab;
- the **C1 controls** (`U+0080`..=`U+009F`).

Newline and tab survive: they are layout, not injection.

The unit tests feed escape-injection payloads and assert that **no control
byte survives** — not that a specific string comes out, but that the class
of attack is gone.

```rust
let payload = "\x1b[2J\x1b[1;1H\x1b]0;stolen\x07\x1b[?1049h";
let clean = sanitize(payload);
assert!(clean.is_empty());
```

## Where the sanitizer is applied

Every write of untrusted text to the terminal goes through it. Today that
is the greeting in `app/container.rs`; in the TUI slice it will be every
rendered string that came from outside the process.

## The shell boundary

When the agentic slice lands:

- `Command::args([...])` with an **argument array**, never a command string;
- per-OS quoting adapters translate the caller's intent — they never
  assemble an untrusted string into code;
- Windows `.cmd` / `.bat` quoting rules get their own adapter;
- the child environment is scrubbed to an allowlist.

## Workspace trust

Hooks, plugins, MCP servers, custom slash commands and shell-executing
project settings require an explicit trust confirmation, remembered per
canonical path. Headless mode never trusts an arbitrary repository without
`--trust-workspace` or an approved policy.

## Secret handling

- the token lives in the OS keystore, or in the environment for CI;
- **never** in a config file, an argv, a log line, a transcript or
  telemetry;
- logs carry a type and an outcome, never a payload;
- the child-process environment is an allowlist.

## `unsafe`

The workspace sets `unsafe_code = "forbid"`. Any `unsafe` block, any
`std::mem::transmute`, any `extern "C"` boundary and any relaxation of the
lint is a BLOCK — the `unsafe-reviewer` agent and the `unsafe-guard` skill
own that review.
