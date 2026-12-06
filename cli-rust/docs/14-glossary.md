# 14 — Glossary

Every term used in this handbook, in one place.

**Adapter** — the layer that owns an effect. In this kit: the process
streams, the config files, the platform paths. The only code allowed to
name the filesystem, the environment or the process.

**Argument array** — the safe way to run a command: a program plus a list of
separate arguments, never a single interpolated string.

**C0 / C1 controls** — the ASCII control characters (`U+0000`..`U+001F`) and
the 8-bit control range (`U+0080`..`U+009F`). The sanitizer removes both.

**Composition root** — the one place that knows every layer and wires them
together. Here: `crates/cli/src/app/container.rs`.

**Consumer-owned port** — a trait declared by the use case that needs it
and implemented by the adapter that provides it. The dependency arrow points
inward.

**Contract** — a shape scripts depend on: an exit code, an envelope, a flag
name. A change is breaking and needs a version bump.

**CSI** — a control sequence introducer: `ESC [`, followed by parameters and
a final byte. It is how a terminal is told to colour text or move the
cursor.

**Crate graph** — the dependency structure of the workspace. Here:
`cli-contracts <- cli-core <- cli`, enforced by the compiler.

**Envelope** — the versioned JSON shape every `--json` output takes:
`{v, ok, data}` or `{v, ok, error}`.

**Exit code** — the number the OS sees when the process ends. The table in
chapter 07 is a contract.

**Golden fixture** — a committed snapshot of the exact bytes a command
emits. A formatting change becomes a reviewed diff.

**Golden test** — the test that compares the emitted bytes to that fixture.

**Headless** — a run where stdout is not a TTY. Promptless, plain, and
usually `--json`.

**Layer wall** — the rule that dependencies point inward, never outward
toward the process.

**Locked by policy** — a configuration key that managed enterprise policy
governs. The user cannot change it and the CLI says so.

**Managed policy** — the administrator's configuration, delivered through an
OS policy location, that overrides every user-controlled layer.

**OSC** — an operating-system command: `ESC ]`, used for the window title,
hyperlinks (OSC 8) and the clipboard (OSC 52).

**Port** — see *consumer-owned port*.

**Preference order** — the config precedence chain in chapter 08.

**PTY** — a pseudo-terminal: the way a test gives a program a terminal that
is not a real one.

**Sanitizer** — the function that strips every control sequence and control
character from untrusted text before it reaches the terminal.

**Slice** — a feature, taken vertically: the pure rule, the contract, the
handler, the effects and the tests, together.

**TTY** — a terminal. `is_terminal()` is the question that decides whether
the CLI is interactive.

**Vertical slice** — see *slice*.

**Workspace trust** — the explicit confirmation that a repository's hooks,
plugins, MCP servers and shell settings may run. Keyed by the canonical
path.
