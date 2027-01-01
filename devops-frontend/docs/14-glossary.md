# 14 - Glossary

Every term used in this kit.

| Term                      | Meaning                                                                                                              |
| ------------------------- | -------------------------------------------------------------------------------------------------------------------- |
| **Artifact**              | The sealed `dist/` tree: the bytes that are published. One artifact serves every environment.                        |
| **Seal**                  | The step that writes `version.json`, `checksums.sha256` and `sbom.cdx.json` into `dist/` and scans it for secrets.   |
| **Entrypoint**            | A mutable file that points at the rest: `index.html`, `config.json`, `version.json`. Served `no-cache`.              |
| **Content hash**          | The digest embedded in an asset's filename. A changed file gets a new name, so the old one can be served immutable.  |
| **Immutable**             | A cache policy of `max-age=31536000, immutable`. The file will never change under that name.                         |
| **Revalidate**            | A cache policy of `no-cache, max-age=0, must-revalidate`. The browser checks with the server every time.             |
| **Version skew**          | The state where a browser runs a build that is not the current one.                                                  |
| **Chunk-load failure**    | A dynamic import that 404s because the shell is older than the asset set it references.                              |
| **RUM**                   | Real User Monitoring: web vitals and errors collected from actual users, sliced by release.                          |
| **SBOM**                  | A Software Bill of Materials: the list of the dependencies in a shipped artifact. Here, derived from the lockfile.   |
| **Provenance**            | The attestation that links an artifact to the commit and the build that produced it.                                 |
| **OAC**                   | Origin Access Control: the AWS mechanism that lets CloudFront read a private bucket without making it public.        |
| **Gradual deployment**    | A rollout that serves the new version to a percentage of the traffic before the full switch.                         |
| **Atomic switch**         | A rollout that re-points an alias at the new version in one step, with the previous version retained.                |
| **SPA fallback**          | The host returning `index.html` with 200 for an unknown **non-file** path. Never a blanket redirect.                 |
| **Runtime config**        | `dist/config.json`: the public, per-environment configuration the shell fetches at boot.                             |
| **Build once**            | Producing one artifact for every environment, with the differences in the runtime config and the edge configuration. |
| **Version polling**       | Fetching `/version.json` on focus and on visibility change to detect a newer release.                                |
| **minApi**                | The minimum API version the running build supports. Below it, the shell forces a refresh.                            |
| **Chunk recovery**        | The one-shot reload that answers a failed dynamic import, guarded against a loop.                                    |
| **Preview**               | A per-pull-request environment with synthetic data, a TTL and an auto-delete.                                        |
| **Purge**                 | Invalidating a cached copy at the edge. A release purges only the entrypoints.                                       |
| **Retention**             | The window during which the previous releases stay reachable, so an old shell can still load its chunks.             |
| **Frozen install**        | `pnpm install --frozen-lockfile --ignore-scripts`: the committed lockfile is the graph, and no install script runs.  |
| **Host portability**      | The rule that no host feature appears in application code; host features live in `deploy/`.                          |
| **Protected environment** | A GitHub environment with required reviewers, scoped secrets and a deployment history.                               |
| **Rollback**              | Switching back to a previously sealed artifact. Never a rebuild.                                                     |
