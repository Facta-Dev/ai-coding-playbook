# 03 — Hexagonal Layers & Crate Topology

The crate graph *is* the layer wall. In Rust the dependency direction is
enforced by the compiler, not by a lint rule a reviewer has to remember.

## The three crates

```text
  crates/cli-contracts        the versioned public surface
    envelope.rs                {v, ok, data|error}
    exit_codes.rs              the 0..143 table
        |
        v
  crates/cli-core             the pure use cases
    greet.rs                   the worked example
    config.rs                  the precedence resolver
    sanitize.rs                the terminal sanitizer
        |
        v
  crates/cli                  the binary
    main.rs                    the composition root
    app/mod.rs                 the clap parser + the mode router
    app/container.rs           the wiring
    adapters/io.rs             the process streams
    adapters/config.rs         the config file + env sources
    adapters/paths.rs          the platform directories
```

## What each crate may do

**`cli-contracts`** — no internal dependency, no terminal, no filesystem, no
clock. It holds the shapes that scripts consume. A change here is a
breaking contract change.

**`cli-core`** — depends on `cli-contracts` only. **No filesystem, no
environment, no process, no terminal types.** The world arrives as ports:
`GreetPorts::now()` is a trait the caller implements; the test implements it
with a frozen clock.

**`cli`** — depends on both and owns every effect. It is the only crate
allowed to name `std::fs`, `std::env` or `std::process`.

## The port, in Rust

A consumer-owned port is a trait **declared by the consumer** (the core) and
**implemented by the producer** (the adapter):

```rust
// cli-core/src/greet.rs — the consumer declares the port.
pub trait GreetPorts {
    fn now(&self) -> u64;
}

// cli/src/app/container.rs — the producer implements it.
struct WallClock;
impl cli_core::greet::GreetPorts for WallClock {
    fn now(&self) -> u64 { /* the wall clock */ }
}
```

The dependency arrow points from the implementation to the declaration, so
the core never learns that a clock exists — only that *something* can tell
the time.

## How the wall is enforced

`crates/cli/tests/architecture.rs` parses the workspace manifests and the
crate sources and fails on:

- `cli-contracts` depending on `cli-core` or `cli`;
- `cli-core` depending on `cli`;
- the strings `std::fs`, `std::env`, `std::process`, `std::io::stdout`,
  `std::io::stderr`, `std::io::stdin`, `IsTerminal`, `ratatui` or `crossterm`
  appearing anywhere in `cli-core`;
- `cli` reaching `cli-core` through a path other than its three public
  modules.

The test is the backup for review. A change that needs the wall relaxed is a
design change, and the design change goes through the ADR list.

## The composition root

`crates/cli/src/app/container.rs` is the only place that knows every layer.
It builds the config stack, wires the use case to the IO adapter, and maps
the result onto the exit-code table. Every other module in the binary
composes at most one seam.
