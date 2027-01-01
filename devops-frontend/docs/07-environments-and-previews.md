# 07 - Environments and Previews

Three environments, three different jobs.

| Environment      | Hosting                      | Backend                 | Data                         | Access                                   |
| ---------------- | ---------------------------- | ----------------------- | ---------------------------- | ---------------------------------------- |
| Preview (per PR) | The host's preview URL       | A preview API namespace | Synthetic                    | Protected (SSO, password, IP), `noindex` |
| Staging          | Production-like host config  | A staging API           | Synthetic, production-shaped | SSO                                      |
| Production       | The production host and zone | The production API      | Real                         | Public per product                       |

## The preview rules

- **A TTL and an auto-delete.** A preview that outlives its pull request is
  a forgotten environment with a public URL.
- **Synthetic data only.** A preview never points at a production API and
  never sees a production dataset.
- **A test identity provider and a test tenant.** The preview's auth is a
  test IdP, not the real one.
- **`noindex`.** A preview URL must never end up in a search index.
- **A comment on the pull request** with the URL and the check results.

## The automated checks on a preview

Every preview gets the same automated checks the production release gets,
minus the traffic:

- the **smoke probes** (`scripts/smoke.sh`): the entrypoint, the config,
  the version file, the asset cache header, the security headers, the
  security policy and the SPA fallback;
- the **a11y check** (axe);
- the **visual regression** check;
- the **Lighthouse CI** run against the performance budgets.

A preview that fails a check is a failed preview. The point of the preview
is to fail before production.

**What this kit ships:** the smoke script and the contract above. It ships
no preview job, no a11y runner and no Lighthouse configuration: the
preview environment belongs to the consumer's host account, and the
`.github/workflows/deploy.yml` in this kit deploys staging and production
only.

## The config per environment

Each preview renders its own `config.json` with the preview's API URL and
the preview's tenant branding. The bytes of the bundle are the same ones
production will serve - only the config and the edge configuration differ.
That is the whole point of [ADR 0001](adr/0001-build-once-configure-at-runtime.md).

## Never point a preview at production

A preview against the production API is a production incident waiting for a
mistyped URL. The rule is absolute, and the enforcement is that the preview's
API base URL comes from the environment's own variables, not from a
shared config.

## The environment surface

| Variable          | Preview               | Staging              | Production              |
| ----------------- | --------------------- | -------------------- | ----------------------- |
| `API_BASE_URL`    | the preview namespace | the staging API      | the production API      |
| `REALTIME_URL`    | the preview namespace | the staging realtime | the production realtime |
| `FLAGS_URL`       | the preview flags     | the staging flags    | the production flags    |
| `TENANT_BRANDING` | `preview`             | `staging`            | the production brand    |

Every value comes from the environment's own variables in CI, or from
`config/env/<environment>.env`. Nothing is shared between environments
except the artifact.

## See also

- [Runtime Config](03-runtime-config.md)
- [Release & Rollout](08-release-and-rollout.md)
