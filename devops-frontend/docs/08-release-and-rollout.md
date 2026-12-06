# 08 - Release and Rollout

## The flow

```text
PR merge
  → build once (artifact D)
  → seal: version.json, checksums, SBOM, provenance
  → deploy to staging (config.json rendered for staging)
  → e2e, a11y, perf, visual, smoke
  → tag web/v1.9.0
  → approval
  → upload version V (not live)
  → smoke against V's preview URL
  → gradual / atomic switch
  → health gates
  → 100%
  → seal the evidence

Rollback: re-point the alias at the previous version (seconds) → verify →
incident note.
```

The build happens **once**. The staging deploy and the production deploy
promote the same bytes; only `config.json` and the edge configuration differ.

## The rollout strategies

| Strategy                    | Mechanism                                                                                               |
| --------------------------- | ------------------------------------------------------------------------------------------------------- |
| **Atomic switch** (default) | The alias, the origin path or the KV entry points at the new version. The previous release is retained. |
| **Percentage canary**       | Cloudflare gradual deployments; an edge function hashing users into buckets; weighted CDN origins.      |
| **Header canary**           | Internal users or test tenants see the new version first, through an edge rule.                         |
| **Per-tenant allowlist**    | The edge or the remote config toggles bundles and features per tenant.                                  |
| **Feature flags**           | Ship dark, enable progressively, with an owner and an expiry.                                           |

The atomic switch is the default because it is the only one whose failure
mode is understood: a switch back is instant and needs no rebuild.

## The health gates

The rollout **halts** when a gate fails. Stale or missing metrics halt it
too: absence of data is not evidence of health.

- **RUM**: LCP, INP and CLS at p75 against the baseline; the JS error rate
  per release; the **chunk-load failure rate**; unhandled promise
  rejections; the API errors attributed to the new release; the success rate
  of the critical journeys; the bounce on first paint.
- **Synthetic**: the critical journeys from several regions against the new
  version.
- **Bake times**: for example 5% then 25% then 50% then 100%, with 10 to 30
  minutes at each step.

## The compatibility ordering

1. The **backend expand** release (additive API and schema) ships first.
2. The **frontend** release ships, using the new capability behind a flag if
   it needs to.
3. The **backend contract** release (removing the old behaviour) ships only
   after the old frontend versions fall below the support threshold - which
   the RUM version distribution tells you - or after the grace window.

The backend contract release is the dangerous one. It is the step that can
break a client the team forgot was still running.

## The rollback

A rollback is a **switch back to a previously sealed artifact**, never a
rebuild. The bytes that were verified are the bytes that go back.

```text
1. identify the previous sealed version
2. re-point the alias / active_release / origin path
3. purge ONLY the entrypoints (/index.html, /config.json, /version.json)
4. re-run the smoke probes
5. write the incident note
```

`.github/workflows/rollback.yml` does steps 1 to 4 and is dispatched by
hand with the target version. The window is seconds: the switch is a
configuration change, not a deployment.

**The assets are not purged.** The previous release's hashed assets must stay
reachable, because tabs left open on the newer shell still ask for them.

## Maintenance and incident modes

- A **maintenance page** served from a separate, always-reachable path.
- A **read-only banner** configurable through the remote config or the edge.
- **Kill switches** for features, shipped with the release that carries them.
- A **status page** link in the shell.
- The incident runbooks live in `PLAYBOOK_DEVOPS_INFRA.md`.

## See also

- [Caching & Version Skew](05-caching-and-version-skew.md)
- [Deploy Automation](11-deploy-automation.md)
- [Observability](09-observability.md)
