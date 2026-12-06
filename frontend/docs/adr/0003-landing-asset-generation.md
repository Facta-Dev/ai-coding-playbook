# ADR 0003 - Landing asset generation

- **Status**: Accepted
- **Date**: 2026
- **Scope**: the generation of brand art (heroes, bands, cards, icons, OG cards) for the landing surface

## Context

The landing surface needs on-brand backgrounds and key-art, but the brand is a
set of color tokens and prompt-language, not a static image library, and there
is no designer to paint each asset by hand. The heimdall-platform frontend
already solved this with a declarative pipeline (`scripts/landing/`) that turns
a `landings.toml` manifest plus a brand palette into a set of generated webp/avif
assets wired through a `<picture>` fallback. The frontend kit needed the same
capability without the heimdall brand baked in.

## Decision

**Port the heimdall `scripts/landing/` pipeline into `frontend/scripts/landing/`,
lifting the brand out of code into a `[brand]` block in `landings.toml`.**

The consequences that matter:

- **Brand is config, not code.** `_landings.py` reads `[brand]` (name, color
  ramp, injected prompt prose, isotype/logotype) instead of hardcoding a
  palette. Re-skinning a product is a one-file change.
- **The app reads a generated manifest.** `public/assets/landings/manifest.json`
  maps each asset key to `{webp, avif, width, height, alt}`. React components
  resolve assets through it, never by hand-writing a path string, and use the
  dimensions to avoid layout shift.
- **Generation is hand-run, not part of `make ci`.** The scripts call Gemini,
  which is non-deterministic, rate-limited, and needs credentials. `make ci`
  stays offline; only the stdlib-only `test_landings.py` may run there.
- **No-overwrite versioning.** Every asset name ends in `-vN`; regeneration
  bumps the version rather than overwriting, which makes the change visible in
  git and keeps the old asset recoverable.

## Alternatives considered

| Option | Why not |
|---|---|
| Commit a static image library | Needs a designer; drifts off-brand as the product changes; cannot regenerate per-page art |
| Generate at build time | Non-deterministic and network-bound; `make ci` would become flaky and slow |
| Keep the heimdall scripts as-is | Hardcoded palette and product copy; the brand would leak across products |
| Inline the palette in each script | Duplicated hexes and prose; re-skinning would touch every file |

## Consequences

- `scripts/landing/` holds the pipeline and `public/assets/landings/` its
  output; both are owned by the integrator, not the app implementers.
- `landings.toml` is the single source of truth for the brand and per-page
  copy; the scripts are generic.
- Adding a page means a `[pages.<page>]` block in `landings.toml`, then a
  generation run — no code change.
- The pipeline needs Python 3.11+ (for `tomllib`) and Pillow (>= 11 for AVIF);
  `vtracer` is optional and only for SVG diagrams. None of these are in the npm
  toolchain, so they are documented, not installed by the build.

## See also

- [Landing assets](../landing-assets.md)
- [ADR 0001 - Vite as the build](0001-vite-as-the-build.md)
- [Testing & CI](../12-testing-and-ci.md)
