# 12 - Testing and CI

## The tiers

| Tier            | Where                                           | What it proves                                                                                                                   |
| --------------- | ----------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------- |
| unit            | `tests/unit/artifact-contract.test.ts`          | The sealed `dist/` has the contracted layout, cache classes and no leaked file                                                   |
| unit (script)   | `tests/unit/seal-dist.test.ts`                  | The seal writes what it promises and fails closed on a planted secret                                                            |
| unit (script)   | `tests/unit/render-config.test.ts`              | The renderer produces a schema-valid config, fails closed on a missing field, and enforces the same schema as the browser parser |
| unit (script)   | `tests/unit/smoke.test.ts`                      | The smoke script has the required argument and the contracted probe list                                                         |
| architecture    | `tests/architecture/host-portability.test.ts`   | `src/` imports no host SDK and hardcodes no host URL                                                                             |
| architecture    | `tests/architecture/no-bundled-secrets.test.ts` | No credential-shaped literal is committed where the browser can read it                                                          |
| evals           | `evals/contracts.test.mjs`                      | The `.claude` layer: agents, skills, commands, the 1:1 mapping, the deploy posture                                               |
| template verify | `scripts/verify-template.sh`                    | The kit itself, renamed in a temp dir, gate by gate                                                                              |

No test touches the network, a real host, a real browser or a real deploy.
The smoke suite asserts the probe contract from the script source, so it
needs no URL.

## The commands

| Command                          | What it proves                                                     |
| -------------------------------- | ------------------------------------------------------------------ |
| `make ci`                        | Typecheck, lint, test, build                                       |
| `make test`                      | The vitest suites                                                  |
| `make evals`                     | `node --test evals/contracts.test.mjs` (native, zero dependencies) |
| `make verify`                    | The kit staged, renamed and gated in a temp dir                    |
| `make seal`                      | The artifact sealed; the secrets scan clean                        |
| `make render-config ENV=staging` | The config rendered and validated                                  |
| `make smoke BASE_URL=...`        | The probes against a deployed URL                                  |

## What `make verify` does

`scripts/verify-template.sh` stages a throwaway copy of the kit in a temp
dir, renames it with `scripts/rename.sh`, and runs every gate on the copy:
the placeholder leak guard, the three `.claude` linters, the instruction
budget, a `bash -n` sweep, the frozen pnpm install, the typecheck, the lint,
the tests, the build, the seal, the config render and the contract evals.

**The working tree is never mutated.** One PASS or FAIL line per stage, and
a failing stage does not abort the run: the point is to report every broken
gate in one pass.

## The frozen install on the renamed copy

This is the reason [ADR 0002](adr/0002-pnpm-and-the-committed-lockfile.md)
exists. A pnpm v9 lockfile carries **no root package name**, so
`scripts/rename.sh` cannot invalidate it and `pnpm install
--frozen-lockfile --ignore-scripts` succeeds on the renamed copy. The npm
sibling kit has to delete and regenerate its lockfile instead, which is why
it cannot run a frozen install.

`scripts/rename.sh` therefore excludes `pnpm-lock.yaml` from the
substitution pass and never deletes it. A future edit that reintroduces the
deletion breaks the verify gate, which is why the exclusion is explicit.

## The CI gate

`.github/workflows/ci.yml` runs on every pull request and every push to
`main`:

```text
install (frozen) → typecheck → lint → format check → test → build
  → seal → render the config → contract evals → actionlint
```

Every action is pinned to a commit SHA. The workflow never rebuilds for a
deploy: it produces the artifact once and uploads it.

## The known limits of the gate

- The **deploy path** needs a real cloud account and a protected production
  environment. Only the static workflow is exercised.
- The **AWS recipe** is a sketch; no terraform binary runs in the gate.
- The **secrets scan** is pattern-based, so it is a rail and not a proof.
- The **SBOM** is derived from the lockfile, not from a full tool analysis.

## See also

- [Build & Seal](02-build-and-seal.md)
- [Deploy Automation](11-deploy-automation.md)
- `PLAYBOOK_TESTS.md`
