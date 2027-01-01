# ADR 0002 — contracts / core / cli crate graph

- **Status:** accepted
- **Applies to:** the `<app>` Rust CLI kit
- **Playbook:** `PLAYBOOK_CLI_RUST.md` section 3

## Context

A CLI has three kinds of code:

1. **the public surface** — the exit codes and the output shapes that
   scripts consume;
2. **the rules** — the use cases, pure over ports;
3. **the effects** — the argv parser, the process streams, the config files,
   the platform paths.

In a single crate these are separated by convention and by review. A
convention is a suggestion; a crate boundary is a compile error. The `cli`
kit (TypeScript) enforces its layer walls with ESLint rules and a
dependency-cruiser config — real, but a lint rule is one `eslint-disable`
away from being gone.

Rust makes the boundary a *type* boundary: a crate that is not a dependency
cannot be imported. That is worth paying for.

## Decision

Three crates, with the dependency direction fixed:

```text
cli-contracts  <-  cli-core  <-  cli
```

- **`cli-contracts`** — the envelope and the exit-code table. Depends inward
  on nothing: no internal crate, no terminal, no filesystem, no clock.
- **`cli-core`** — the pure use cases. Depends on `cli-contracts` only. No
  filesystem, no environment, no process, no terminal types. The world
  arrives as ports.
- **`cli`** — the binary. Depends on both, owns every effect, and wires
  them in one composition root (`crates/cli/src/app/container.rs`).

The wall is **also** asserted by a test
(`crates/cli/tests/architecture.rs`) that parses the manifests and the
sources. The compiler is the primary enforcement; the test is the backup
for the cases the compiler cannot see (a `std::fs` inside `cli-core`, an
unexpected path into a module).

## Consequences

**Good**

- The layer wall cannot be violated without deleting a dependency edge in a
  `Cargo.toml` — a visible, reviewable change.
- `cli-core` is testable without a terminal, a network or a clock.
- The contract crate is a single place a consumer can depend on. A script
  author reads one file to learn the exit codes.
- A fourth crate needs an ADR, because a fourth crate means the wall moved.

**Bad**

- Three crates is more ceremony than one for a tiny program. The
  `greet` example is small enough that the ceremony is visible.
- `cli-core` cannot use a dependency that `cli` also uses without the
  version being declared in the workspace — one more place to look.
- The public surface of `cli-core` is three modules. Anything the binary
  needs beyond them is a sign that the core is missing an abstraction, or
  that the binary is reaching where it should not.

## Why the crate names stay literal

**Cargo rejects `<` and `>` in a package name.** A workspace whose members
are `crates/<app>-core` does not parse: `cargo metadata` fails, and no gate
can run against the template as shipped. The `rust` kit solves this by
renaming the member directories in `rename.sh`; that is a *directory rename*
step, which means the gates can only ever run on an instantiated copy.

This kit takes the other trade: the crate names are literal (`cli`,
`cli-core`, `cli-contracts`) and the workspace parses as shipped, so
`cargo fmt`, `cargo clippy` and `cargo test` all run against the template
itself. The product token stays a `rename.sh` text substitution plus one
`[[bin]]` name rewrite.

The cost is honest: the crate names stay generic until you rename them. A
team that wants product-prefixed crates renames the three directories **and**
rewrites the `members` list and the `[workspace.dependencies]` paths, in one
commit, and re-runs the gate afterwards.

## Alternatives considered

**One crate with modules**: the layer wall becomes a naming convention.
Cheaper to set up, and the wall erodes the first time someone needs a
dependency in the "pure" module.

**Two crates** (`core` + `cli`, with the contracts inside `core`): fewer
crates, but the public surface is then reachable only by depending on the
whole core — so a consumer pulls in the rules to get the exit codes. The
contract is the part with the longest lifetime and the most consumers; it
gets its own crate.

**A `contracts/` directory of JSON Schema files instead of a crate**: the
schema can be read by a non-Rust consumer, but it is no longer checked by
the compiler, and the Rust types and the schema drift. A generated schema
from the types would fix the drift at the cost of a build step.

## Rollback criteria

Revisit this ADR when:

- the core outgrows the three-crate shape and the ceremony costs more than
  the wall protects (measure it: count the times the wall caught a real
  defect in the first year);
- a second binary (a daemon, a completion generator) needs the same
  contracts and a fourth crate becomes justified;
- the team decides it wants product-prefixed crates and accepts that the
  pre-rename gates can then only run inside `verify-template.sh`.
