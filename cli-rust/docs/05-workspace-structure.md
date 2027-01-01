# 05 — Workspace Structure

The tree of the template, and how to instantiate it.

## The tree

```text
cli-rust/
  Cargo.toml              workspace root
  rust-toolchain.toml     the pinned toolchain
  rustfmt.toml            shared rustfmt config
  clippy.toml             clippy MSRV + disallowed methods
  deny.toml               cargo-deny policy
  justfile                the task runner
  Makefile                the public gate surface
  README.md  AGENTS.md  MEMORY.md  CLAUDE.md -> AGENTS.md
  .env.example            the runtime env contract
  .github/workflows/      ci.yml, evals-live.yml
  crates/
    cli-contracts/{Cargo.toml,src/{lib,envelope,exit_codes}.rs}
    cli-core/{Cargo.toml,src/{lib,greet,config,sanitize}.rs}
    cli/{Cargo.toml,src/{main,app/*,adapters/*,bin/smoke.rs},tests/*}
  evals/
    Cargo.toml  src/lib.rs  tests/{contracts,tree}.rs
    fixtures/{valid,invalid}/*.md
    run-live.sh
  scripts/
    rename.sh  verify-template.sh  leak-guard.sh
    lint-agents.sh  lint-skills.sh  lint-commands.sh
    instruction-budget.sh  install-claude-runtime.sh
    hooks/{guard-bash.sh,knowledge-sync.sh}
  .claude/
    manifest.json  settings.json
    agents/{core,client,security,testing}/*.md
    skills/*/{SKILL.md,CREDITS.md}
    commands/*.md
    schemas/*.schema.md
    rules/playbooks.md
  docs/
    00..14-*.md  README.md  adr/0001..0002
```

## Instantiating

```bash
bash scripts/rename.sh mycompany acme
cargo build
make ci
```

`rename.sh`:

1. substitutes `<scope>` → `acme`, then `<APP>` → `MYCOMPANY`, then `<app>`
   → `mycompany` across every text file except `scripts/`, `evals/fixtures/`,
   `evals/src/` and `evals/tests/`;
2. rewrites the `[[bin]] name = "cli"` in `crates/cli/Cargo.toml` to
   `mycompany`.

## Why the crate names stay literal

Cargo rejects `<` and `>` in a package name. A workspace whose members are
`crates/<app>-core` does not even parse — `cargo metadata` fails — so the
gates could never run against the template as shipped. This kit therefore
ships `cli`, `cli-core` and `cli-contracts`, and the product token stays a
text substitution.

The cost is honest and worth stating: the crate names are generic until you
rename them. If you want product-prefixed crates, rename the three
directories **and** rewrite the `members` list and the
`[workspace.dependencies]` paths. Do it in one commit, and re-run the gate
afterwards.

## The lockfile

No `Cargo.lock` is committed. After `rename.sh`, run `cargo build` and commit
the lockfile to your **product** repo for reproducible CI. Never commit it
inside the skeleton.

## The always-on instruction set

`AGENTS.md` (and `CLAUDE.md`, a symlink to it) plus every path-less
`.claude/rules/*.md` load on every turn. `scripts/instruction-budget.sh`
fails when that set exceeds the harness budget. The playbooks are reached
through a path-scoped rule, never `@`-imported.
