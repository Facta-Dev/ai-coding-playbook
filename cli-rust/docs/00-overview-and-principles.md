# 00 — Overview & Principles

The entry chapter. It states the one structural idea — **one pure core over
consumer-owned ports, with a versioned stdout/stderr and exit-code contract**
— and the principles that follow.

## 1. The problem this solves

A scriptable CLI is not one program with one consumer. It is one core with
several front ends — the interactive TUI, print mode, the resource
subcommands and (later) an RPC server — that all read the same result, and a
fleet of shell scripts that branch on its exit codes and parse its output.

Write it as one flat bundle and you get a core that knows about terminals, a
handler that writes UI chrome into a pipe, and an exit code that drifts
without anyone noticing. The architecture keeps them apart with one
discipline: **dependencies point inward, toward the rules, never outward
toward the process.**

```text
  cli-contracts  <-  cli-core  <-  cli
   (the public     (the pure     (the binary:
    surface)        use cases)    adapters + router)
```

## 2. The five principles

1. **The process is an adapter.** `crates/cli/src/adapters/` is the only
   place that touches the filesystem, the environment or the process streams.
   `crates/cli-core/` is pure. `crates/cli/src/main.rs` only wires.
2. **stdout is data, stderr is diagnostics.** The split is the contract.
   Anything that mixes them corrupts every pipeline downstream.
3. **The exit code and the envelope are versioned contracts.** A script
   branches on them; a silent drift is a breaking change with no deprecation
   window.
4. **Degrade, never hang.** When stdout is not a TTY the CLI is promptless
   and plain. A prompt in a pipe is a hang.
5. **Deny by default.** Untrusted text is sanitized before it renders, a
   secret never lands in a config file, and no artifact ships unsigned.

## 3. What this slice contains

- the three crates and the wall between them;
- the versioned envelope and the exit-code table;
- one typed feature slice (`greet`) as the worked example;
- the layered config resolver;
- the terminal sanitizer;
- the `cargo` gate and the `.claude` layer.

What it deliberately does **not** contain is listed in
[the README](../README.md#out-of-scope-in-this-slice): the interactive TUI,
`stream-json`, the SDK / RPC transport, the updater and signing, and the
managed-policy reader. Each is a documented boundary, not an oversight.

## 4. The chapter map

| #  | Chapter                                                        |
| -- | -------------------------------------------------------------- |
| 01 | [Platform Model & Execution Contexts](01-platform-model-and-execution-contexts.md) |
| 02 | [Terminal Lifecycle](02-terminal-lifecycle.md)                 |
| 03 | [Hexagonal Layers & Crate Topology](03-hexagonal-layers-and-crate-topology.md) |
| 04 | [Vertical Slicing](04-vertical-slicing.md)                     |
| 05 | [Workspace Structure](05-workspace-structure.md)               |
| 06 | [Command & Permission Surface](06-command-and-permission-surface.md) |
| 07 | [Output & Exit-Code Contract](07-output-and-exit-code-contract.md) |
| 08 | [Config & State](08-config-and-state.md)                       |
| 09 | [Managed Enterprise Policy](09-managed-enterprise-policy.md)   |
| 10 | [Security & the Sanitizer](10-security-and-sanitizer.md)       |
| 11 | [Observability](11-observability.md)                           |
| 12 | [Testing & CI](12-testing-and-ci.md)                           |
| 13 | [Playbooks](13-playbooks.md)                                   |
| 14 | [Glossary](14-glossary.md)                                     |
