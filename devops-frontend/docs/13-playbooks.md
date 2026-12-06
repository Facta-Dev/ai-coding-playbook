# 13 - Playbooks

The changes you will make most, each with the files it touches and the gate
that proves it.

## Change the cache policy

1. `public/_headers` - the canonical cache rule for the path class.
2. `deploy/nginx/nginx.conf` - the Nginx expression of the same rule.
3. `deploy/aws/main.tf` - the CloudFront cache policy, if the class is
   served there.
4. `tests/unit/artifact-contract.test.ts` - assert the new class.

**Gate**: `pnpm run test` plus a smoke probe against a deployed URL.

**Watch for**: a long-lived cache on an entrypoint, and a mutable cache on a
hashed asset. Both are BLOCKs.

## Change the CSP

1. `public/_headers` - the directive and its sources.
2. `deploy/nginx/nginx.conf` - the same policy, natively.
3. `config.template.json` - a per-environment origin belongs in the runtime
   config, not in the canonical file.
4. `scripts/render-config.sh` - if the CSP needs a per-environment origin.

**Gate**: `pnpm run test`, plus `/csp-review` against the resources the app
actually loads.

**Watch for**: an `unsafe-inline` crutch, and a source the app does not
load.

## Add a host

1. `deploy/<host>/` - the recipe.
2. `public/_headers` - only if the host cannot read it verbatim; the
   canonical policy stays canonical.
3. `.github/workflows/deploy.yml` - the upload command.
4. `docs/04-hosting-targets.md` - the matrix row.

**Gate**: `pnpm run ci` plus `/new-web-deploy` to check the recipe against
the portable contract.

**Watch for**: a host SDK imported by `src/`. The recipe belongs in
`deploy/`.

## Change the runtime config schema

1. `config.template.json` - the token.
2. `src/config.ts` - the field and the strictness.
3. `scripts/render-config.sh` - the validation and the required-variable
   list.
4. `src/main.ts` - if the new field changes the boot.
5. `tests/unit/render-config.test.ts` - the valid and the failing case.

**Gate**: `pnpm run test`.

**Watch for**: the shell renderer and the browser parser disagreeing. They
must enforce the same schema.

## Cut a release

1. `make ci` - the gate.
2. `make seal` - the artifact identity.
3. `make evals` - the contract layer.
4. `/release-prep` - the evidence bundle and the pull request body.
5. A human: review, merge, tag, approve the production environment.

**Gate**: the gate output, quoted from this session.

**Watch for**: a rebuild in the deploy job. The artifact is promoted, never
rebuilt.

## Roll back

1. Identify the previous sealed version.
2. `.github/workflows/rollback.yml` - dispatch it with the version.
3. Re-run the smoke probes.

**Gate**: the smoke probes against the rolled-back URL.

**Watch for**: purging the assets. Purge **only** the entrypoints; the old
hashed assets must stay reachable for the tabs that still use them.

## Change the artifact layout

1. `vite.config.ts` - the output naming.
2. `scripts/seal-dist.sh` - the files it writes.
3. `public/` - the files that ship.
4. `tests/unit/artifact-contract.test.ts` - the assertions.
5. `docs/01-artifact-layout.md` - the table.

**Gate**: `pnpm run test`.

**Watch for**: anything that reads a path from the layout outside the
contract.

## See also

- [Testing & CI](12-testing-and-ci.md)
- [Playbooks](13-playbooks.md) in `PLAYBOOK_DEVOPS_FRONTEND.md`
