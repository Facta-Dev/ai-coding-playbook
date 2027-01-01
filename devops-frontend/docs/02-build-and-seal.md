# 02 - Build and Seal

The build produces the bytes; the seal describes them. Two separate steps,
because the description must be produced from the finished artifact, not
alongside it.

## The build rules

- **Frozen install.** `pnpm install --frozen-lockfile --ignore-scripts`. The
  committed `pnpm-lock.yaml` is the dependency graph; `--ignore-scripts`
  keeps a dependency's install script from running during the build.
- **Content-hashed filenames.** `vite.config.ts` names every emitted file
  `assets/[name]-[hash].[ext]`. A changed file always gets a new name.
- **One artifact for every environment.** The build reads no environment
  variable. See [ADR 0001](adr/0001-build-once-configure-at-runtime.md).
- **No secrets in the bundle.** Only public identifiers reach it. The scan
  in the seal is the backstop.
- **Private source maps.** `build.sourcemap` is on so the error tracker gets
  usable stacks, but the maps are uploaded privately with the release name
  and are not published. The artifact-contract test asserts no `.map` is
  reachable.
- **Bundle budgets.** The per-route JavaScript ceiling from
  `PLAYBOOK_DEVOPS_FRONTEND.md` section 10 is a threshold the consumer wires
  into its own pipeline. This kit ships the threshold and the artifact it
  measures; it ships no budget checker (see
  [Performance Gates](10-performance-gates.md)).

## Handoff from the application build

This kit does not own the app build. The frontend contract
(`PLAYBOOK_FRONTEND.md`, kit `frontend/`) runs `npm ci && npm run build` and
leaves `dist/`; `scripts/deploy-frontend.sh <frontend-repo> [--env=NAME]`
builds it, replaces this kit's `dist/` with that artifact, seals it and renders
the runtime config. A rebuild per environment is an anti-pattern: only
`config.json` and the edge configuration change.

## The seal

`scripts/seal-dist.sh` runs after the build and writes three files into
`dist/`:

| File               | Content                                                                     |
| ------------------ | --------------------------------------------------------------------------- |
| `version.json`     | `{version, commit, builtAt, assetsManifest, minApi}` - the release identity |
| `checksums.sha256` | one `sha256` line per file in `dist/`, except the checksum file itself      |
| `sbom.cdx.json`    | a CycloneDX 1.5 document derived from `pnpm-lock.yaml`                      |

It then runs the **secrets scan** over `dist/` and exits nonzero when it
finds a credential-shaped value. A sealed artifact is therefore an artifact
whose identity is known, whose bytes are checksummed, whose dependencies are
listed, and which is known not to carry a credential.

The assets manifest in `version.json` is the sorted list of the hashed
asset names. It is the map an incident needs: "which chunks did this release
publish?".

## What the SBOM is and is not

The SBOM is derived from `pnpm-lock.yaml` with the node standard library: no
new dependency, no network, deterministic output. That makes it a
**simplified** CycloneDX document rather than a full tool-generated one.

If your compliance regime requires a full SBOM, swap in a pinned
`cyclonedx` tool and say so in the release evidence. Do not let the
simplified file pass as complete.

## What the secrets scan is and is not

The scan is **pattern-based**: private key headers, long bearer tokens,
`password = "..."` assignments, AWS access key ids, GitHub and OpenAI-style
tokens, JWTs. It is the same pattern set as the secret half of
`scripts/leak-guard.sh`.

It is a **rail, not SAST**. It catches high-signal credential shapes and it
will miss an obfuscated secret, a low-entropy password, or a credential
encoded in a way the patterns do not match. It is worth having. It is not a
proof of absence.

## The seal in the pipeline

```text
pnpm install --frozen-lockfile --ignore-scripts
pnpm run build
bash scripts/seal-dist.sh --version "$VERSION" --commit "$COMMIT"
```

In CI the seal runs as its own step, and the artifact that is uploaded is
the sealed one. The deploy job verifies the checksums before publishing.

## See also

- [Artifact Layout](01-artifact-layout.md)
- [Deploy Automation](11-deploy-automation.md)
- [Testing & CI](12-testing-and-ci.md)
