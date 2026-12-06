# ADR 0001 - Build once, configure at runtime

- **Status**: Accepted
- **Date**: 2026
- **Scope**: how the `<app>` web artifact differs between environments

## Context

The kit deploys one web application to at least three environments (preview,
staging, production) and to more than one host (Cloudflare, AWS, a
self-hosted Nginx). The naive way to serve three environments on three hosts
is to rebuild the bundle per environment and per host: three build pipelines,
three lockfile resolutions, three sets of bytes to compare when something
breaks.

That approach makes the bytes untested. The artifact a user runs in
production was never the artifact the test suite ran against, and the
difference between environments is invisible to every gate. It also multiplies
the build time and the dependency-resolution surface by the number of
environments.

`PLAYBOOK_DEVOPS_FRONTEND.md` rule 1 states the constraint directly: build
once, configure at runtime. The environment differences are a runtime
`config.json` and the edge configuration, and the config contains no secret
because it is fetched by every browser.

## Decision

**One artifact for every environment. The differences live in
`dist/config.json` and in the edge configuration.**

- The build reads no environment variable. `vite.config.ts` produces the
  same `dist/` on a laptop and in CI.
- `config.template.json` lives in the repository, not in `public/`, so it is
  never baked into the artifact.
- `scripts/render-config.sh` renders the template into `dist/config.json` at
  deploy time, validates it against the schema and fails closed.
- `src/config.ts` parses the rendered file strictly: an unknown key is an
  error, and the boot fails fast with a readable error state.
- `dist/config.json` is served `no-cache`: it is the mutable pointer to the
  environment, exactly like `index.html` and `version.json`.

## Alternatives considered

| Option                                          | Why not                                                                                                                                                                              |
| ----------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Rebuild per environment                         | The production bytes were never the tested bytes; every environment multiplies the build and the dependency resolution.                                                              |
| Bake the environment values into the bundle     | The bundle is public and cached forever. A baked value cannot be changed without a new build, and a rebuild cannot be avoided without breaking the atomic-switch and rollback model. |
| Read the environment at runtime from the server | Adds a runtime dependency to every page load and a failure mode the artifact contract does not cover; the config file is one fetch the shell already makes.                          |
| One config per environment baked at build time  | Same as rebuilding per environment, with an extra file.                                                                                                                              |

## Consequences

- The gates in CI run against the exact bytes that are promoted. A staging
  failure means the production artifact is broken, not merely similar.
- A rollback is a switch to a previously sealed artifact, not a rebuild. It
  takes seconds and needs no dependency resolution.
- The runtime config is public by construction. `scripts/render-config.sh`
  refuses a secret-shaped value, and `scripts/seal-dist.sh` scans `dist/`
  for one afterwards.
- The environment variables that feed the render step (`API_BASE_URL`,
  `REALTIME_URL`, `FLAGS_URL`, `TENANT_BRANDING`) are the complete
  environment surface of the application. They are listed in
  `.env.example`.
- A field added to the config is a schema change in three places: the
  template, the renderer and the browser parser. The parser and the renderer
  must agree, and the schema-parity test in
  `tests/unit/render-config.test.ts` is what keeps them honest.

## See also

- [ADR 0002 - pnpm and the committed lockfile](0002-pnpm-and-the-committed-lockfile.md)
- [ADR 0003 - Minimal SPA without a framework](0003-minimal-spa-without-a-framework.md)
- [Runtime Config](../03-runtime-config.md)
