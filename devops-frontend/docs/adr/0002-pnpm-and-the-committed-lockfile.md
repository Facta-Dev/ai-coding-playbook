# ADR 0002 - pnpm and the committed lockfile

- **Status**: Accepted
- **Date**: 2026
- **Scope**: the package manager and the dependency graph of the deploy kit

## Context

The sibling kits in this repository use pnpm and deliberately never commit a
lockfile: the first install happens on the renamed copy, after
`scripts/rename.sh`. The `frontend/` kit uses npm and commits its
`package-lock.json`.

This kit sits between the two conventions and departs from both:

- `PLAYBOOK_DEVOPS_FRONTEND.md` section 3.2 mandates **frozen dependency
  installs** (`--frozen-lockfile`, `--ignore-scripts`) and a reproducible
  artifact. A kit with no committed lockfile cannot run a frozen install: the
  graph is resolved at install time, and two installs of the same commit can
  produce different bytes.
- The deploy path promotes ONE artifact across environments. If the
  dependency graph can drift between the build job and the consumer of the
  artifact, "the same artifact" stops being a meaningful claim.

The pnpm lockfile format makes this unusually clean. A **pnpm v9 lockfile
carries no root package name field**: the `importers` map is keyed by
directory (`.`), and the resolved versions sit under it. An npm
`package-lock.json`, by contrast, embeds the package name at the root, so a
rename changes the lockfile and invalidates it.

## Decision

**Use pnpm, and commit `pnpm-lock.yaml`.**

- `package.json` declares `"packageManager": "pnpm@11.10.0"`.
- `scripts/rename.sh` excludes `pnpm-lock.yaml` from the substitution pass
  and never deletes it, so the rename cannot invalidate it.
- `scripts/verify-template.sh` runs `pnpm install --frozen-lockfile
--ignore-scripts` on the staged, renamed copy, and the frozen install
  succeeds there exactly as it does in the repository.
- The install never runs a dependency's install script
  (`--ignore-scripts`): the build must not execute third-party code.

## Alternatives considered

| Option                        | Why not                                                                                                                                                      |
| ----------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| pnpm, no committed lockfile   | The sibling convention. But the playbook mandates a frozen install, and the deploy path promotes one artifact, so the graph must be pinned.                  |
| npm with a committed lockfile | The `frontend/` convention. npm's lockfile embeds the root package name, so `rename.sh` must delete and regenerate it, and the frozen install is impossible. |
| npm, no committed lockfile    | Same reproducibility problem as pnpm without a lockfile, plus a toolchain split inside the kit.                                                              |
| yarn                          | A third toolchain for the same output.                                                                                                                       |

## Consequences

- The committed `pnpm-lock.yaml` is the source of truth for the dependency
  versions the gates exercise. A drift between the lockfile and
  `package.json` fails the frozen install, which is the intended behaviour.
- `.gitignore` deliberately does NOT ignore the lockfile.
- **This is an explicit deviation from the repository's stated `INV-T3`
  factory invariant**, which says the pnpm sibling kits ship no lockfile.
  The deviation is deliberate and is recorded here and in
  `docs/12-testing-and-ci.md`. A future change to `INV-T3` should exempt
  this kit by name rather than remove the lockfile.
- The lockfile is an exception to `scripts/rename.sh`'s "text only"
  convention, and the script's exclusion list carries it explicitly so a
  future edit does not reintroduce the deletion.
- A consumer who renames the kit keeps a working frozen install, which is
  what makes `make verify` meaningful on the renamed copy.

## See also

- [ADR 0001 - Build once, configure at runtime](0001-build-once-configure-at-runtime.md)
- [Testing & CI](../12-testing-and-ci.md)
