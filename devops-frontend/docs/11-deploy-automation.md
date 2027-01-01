# 11 - Deploy Automation

The pipeline contract. Every rule here exists because the alternative has
produced an outage.

## Build once, promote the same bytes

The build job produces **one** sealed artifact and uploads it. The staging
and production jobs **download that artifact**; they never rebuild. The
production deploy renders a `config.json` for production and uploads the
same bytes.

A rebuild in the production job is the failure this rule exists to prevent:
the production artifact would be a different artifact from the tested one,
and no gate would say so.

## OIDC instead of a stored credential

The deploy job authenticates to the host with a **short-lived OIDC token**,
not with a stored API token. Where the host does not support federation, a
scoped token in a **protected environment** is the fallback, with the
shortest lifetime the host accepts.

A stored long-lived credential is a standing invitation. It is also the
credential that outlives the person who needed it.

## The protected production environment

The production job declares `environment: production`. That environment has
**required reviewers**, so a human approves the deploy, and the deployment
history is the rollback's index.

## Provenance and evidence

The build job attests the build provenance of `dist/` and uploads the sealed
artifact with a retention window. The deploy job verifies the checksums
before publishing.

The evidence bundle for a release carries:

- the gate output (typecheck, lint, tests, build);
- the artifact checksums;
- the SBOM;
- the provenance attestation;
- the a11y, visual and Lighthouse reports;
- the CSP report summary;
- the third-party inventory;
- the approvals;
- the rollout log.

## The pipeline stages

| Stage     | What it does                                       | Gate                        |
| --------- | -------------------------------------------------- | --------------------------- |
| install   | `pnpm install --frozen-lockfile --ignore-scripts`  | the frozen install succeeds |
| typecheck | `tsc` over the sources and the tests               | no type error               |
| lint      | ESLint with the host-portability wall              | no violation                |
| test      | the unit, artifact, architecture and script suites | all green                   |
| build     | `vite build` into `dist/`                          | the build succeeds          |
| seal      | version.json, checksums, SBOM, the secrets scan    | the scan is clean           |
| render    | `dist/config.json` for the environment             | the render is valid         |
| attest    | the build provenance                               | the attestation succeeds    |
| upload    | the artifact to the host, as a version             | the upload succeeds         |
| smoke     | the probes against the version URL                 | every probe passes          |
| promote   | the switch (atomic or gradual)                     | the health gates hold       |

## The rollback automation

`.github/workflows/rollback.yml` is dispatched by hand with a version. It
downloads that sealed artifact, renders the config, verifies the checksums,
re-points the active release, purges **only** the entrypoints and re-runs
the smoke probes.

The rollback is a configuration change, so it is fast and it does not need
the registry, the toolchain or a rebuild.

## What the deploy path cannot prove

`deploy.yml` needs a real cloud account and a protected production
environment. **Only the static workflow and the local gates are exercised in
CI.** The deploy path ships untested by construction, and that is stated
here rather than left to be discovered.

The same is true of the AWS recipe: no terraform binary runs in the gate, so
it can drift from real AWS behaviour silently. It is labelled a sketch for
that reason.

## See also

- [Release & Rollout](08-release-and-rollout.md)
- [Build & Seal](02-build-and-seal.md)
- [Hosting Targets](04-hosting-targets.md)
