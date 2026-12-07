---
paths:
  - "scripts/landing/**"
  - "public/assets/landings/**"
---

# Landing asset pipeline rules

Binding (read before editing here): `docs/landing-assets.md`,
`scripts/landing/landings.toml`, `docs/adr/0003-landing-asset-generation.md`
and `.claude/rules/frontend.md`.

- The asset pipeline is `scripts/landing/` (`landings-gen.py` +
  `landings-avif.py` + the per-asset scripts) driven by
  `scripts/landing/landings.toml`. Generate through the pipeline; never
  hand-edit a generated asset or add a second generator.
- Brand is config: colors, palette prose and the anchor live in the `[brand]`
  block of `landings.toml`; no script hardcodes a hex or product copy. The
  anchor is generated first with `--no-ref`; every other asset pins to it. The
  `palette`/`palette_bg`/`exclude_warm` prose is injected, never named in a
  scene description.
- Every output name carries `-vN`; regenerate by bumping the version, never by
  overwriting. `landings-gen.py --dry-run` plans with no spend; the runner
  skips existing assets.
- The manifest is the app contract: the generator writes
  `public/assets/landings/manifest.json`; the UI resolves assets through
  `src/views/landings/landing-manifest.ts`, never a hand-written path.
- `python3 scripts/landing/test_landings.py` is the offline pipeline test.
  Generation is hand-run and non-deterministic (calls an image model): it is
  never wired into `make ci`. No secrets, tokens or production data in a
  prompt, script or generated asset.
