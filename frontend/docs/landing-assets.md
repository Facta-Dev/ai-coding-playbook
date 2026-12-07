# Landing assets

How brand art for the landing surface is generated and wired. The pipeline is
ported from the heimdall-platform `scripts/landing/` set, with the brand lifted
out of code into `scripts/landing/landings.toml` `[brand]`. Every color, every
prompt palette block, and every product name is config, never a hardcoded
literal in a script.

## 1. The contract

- **Brand is config.** `landings.toml` `[brand]` carries the name, the color
  ramp, the injected prompt prose (`palette` / `palette_bg` / `exclude_warm`),
  and the isotype/logotype paths. `_landings.py` reads it; no script names a
  CSS color or a product in its scene description.
- **The anchor discipline.** One hero is generated first with `--no-ref`; every
  other background and card pins `--ref` to it, so the whole set inherits one
  palette, one light, one texture. `landings-gen.py` refuses to run without the
  anchor on disk.
- **Bands are texture, cards are key-art.** Bands sit behind a scrim
  (~18-28% visible); cards render at 100% on an opaque card.
- **Every asset name ends in `-vN`.** Regenerate by bumping the version, never
  by overwriting in place (the runner aborts on an unversioned name).

## 2. The pipeline

| Script | Makes | Output (under `public/assets/landings/`) |
|---|---|---|
| `landings-gen.py` | declarative runner over `landings.toml` | all of the below, plus `manifest.json` |
| `landings-bg.py` | full-bleed background, 16:9 (`--target mobile` -> 9:16) | `web/<name>/bg.webp` (<=1920px) |
| `landings-images.py` | card key-art, 3:2 (center-crop via `--aspect`) | `images/<page>/im-<name>.webp` (<=1200px) |
| `landings-icons.py` | glow icons, transparent PNG | `icons/<page>/ic-<name>.png` (128px) |
| `landings-svg.py` | multi-layer vector diagrams (needs vtracer) | `svg/<page>/sv-<name>.svg` |
| `landings-avif.py` | `.avif` sidecar for every wired webp | `.avif` next to each `.webp` |
| `og-share-images.py` | OG/Twitter cards composited from the hero | `public/og-<slug>.jpg` (1200x630) |
| `gen-brand-icons.py` | favicon/app-icon ladder from the isotype | `public/favicon.ico`, `public/icons/*` |

Shared core: `_landings.py` — the brand palette, output paths, and the Gemini
transport (auth + retry + Vertex rotation). Deps: `pip install -r
scripts/landing/requirements.txt` (`pillow>=11`; `vtracer` only for
`landings-svg.py`). AVIF encoding needs a Pillow wheel >= 11 (bundles libavif).

Auth chain (first match wins): Vertex (gcloud login or a service account) ->
`$GEMINI_API_KEY` -> `~/.claude/settings.json` -> `~/.config/nanobanana/key`.
Vertex project ids are never baked in — set `LANDINGS_VERTEX_PROJECTS`
(comma-separated) for the org that owns the quota.

## 3. Run

```bash
python3 scripts/landing/test_landings.py            # offline: config + logic
python3 scripts/landing/landings-gen.py --dry-run    # validate the manifest
python3 scripts/landing/landings-gen.py              # generate what's missing
python3 scripts/landing/landings-avif.py             # AVIF sidecars (mandatory)
```

The filesystem is the cache: existing assets are skipped, so a re-run resumes
after a timeout. There is no `--force`.

## 4. AVIF / WebP

Generated art ships as **AVIF with webp fallback**: run `landings-avif.py` after
every generation batch, then wire `<picture><source type="image/avif"><img>`
wherever an `<img>` is used. Measured defaults: q45 cards / q55 heroes. Bands
wired as CSS textures stay webp (no fallback mechanism there).

## 5. Dimensions and alt text

| Asset | Dimensions | Alt text |
|---|---|---|
| Background (hero/band) | 16:9, <=1920px | decorative: `alt=""` + `aria-hidden` |
| Card key-art | 3:2, <=1200px | content: alt describes the subject (from the manifest) |
| Icon | 128px square | decorative (adjacent label carries meaning) |
| OG card | 1200x630 | n/a (served to crawlers, not rendered) |

The manifest carries `width`/`height` so the app can reserve space and avoid
layout shift (CLS) — no image should size itself after paint.

## 6. Versioning and caching

`public/` is served without content hashing, so the **no-overwrite rule** is the
invalidation strategy: bump `-v1` -> `-v2` in `landings.toml` and point the page
at the new name. The old asset stays on disk and the change is visible in git.

## 7. Verification

```bash
python3 scripts/landing/test_landings.py            # pure logic, offline
python3 scripts/landing/landings-gen.py --dry-run   # manifest validity, no calls
```

Then look at the asset **on the brand base color** — not on a white artboard. A
generated asset is judged in context or not at all.

## Recompression (pre-deploy)

`python3 scripts/landing/landings-optimize.py` recompresses already-generated
bands (q35, seen under the scrim) and cards (q65) in place, with no API call;
heroes stay untouched. It is idempotent and must run before a deploy, never
against live production assets.
