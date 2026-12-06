#!/usr/bin/env python3
"""Generate .avif next to existing .webp landing assets. No regeneration, no API.

MEASURE BEFORE WIRING. The wiring (<picture> with webp fallback) is
disproportionate churn for a lazy set (44+ inline <img> + service heroes
(HeroSection/HeroMedia)). This script exists to answer "is the ~40% AVIF saving
real on OUR images?" before touching the wiring. The measured answer
(2026-07-18):
NOT 40% at parity — see CURVE below. The format gains little over an already
tuned webp q65; the 40% only shows up pushing quality below the banding floor.

MEASURED CURVE (sample of 6 cards + 13 heroes), % off vs the current .webp:
  CARDS (webp q65): q40 -38% | q45 -25% | q50 -11% | q55 +2% | q60 +19%
  HEROES (webp):    q50 -28% | q55 -17% | q60  -1% | q65 -10%
  → q45 cards / q55 heroes are the safe defaults (don't cross the cards' banding
    floor, don't grow the file). q40 cards gives -38% BUT it is past the
    cards' banding floor (q45) — risks banding on visible art.

SCOPE — only assets wired with <img> (where <picture>+fallback is viable):
  - CARDS: public/assets/landings/images/**/im-*.webp
  - HEROES: every bg.webp under public/assets/landings/web/*/bg.webp
  - BANDS: NO. Served via CSS --section-bg, no fallback mechanism: a browser
    without AVIF (rare, but real) would lose the band texture.
    The webp in CSS stays as-is. Generating .avif without wiring = dead weight.

This script is ADDITIVE: it writes NEW .avif
files next to the .webp, it doesn't overwrite the live one. No cache-invalidation
trap (public/ is served without hash, expires 30d): run it whenever you like,
it's not pre-deploy-only. The cache risk comes with the wiring, not this script.

IDEMPOTENT: skips a .avif if it exists AND is newer than its .webp. --force
to re-encode (e.g. if you lowered the default quality).

Usage:
  python3 scripts/landings-avif.py --dry-run     # measure the ceiling, writes nothing
  python3 scripts/landings-avif.py               # write the .avif files
  python3 scripts/landings-avif.py --force       # re-encode existing ones
  python3 scripts/landings-avif.py --cards-q 40  # override cards quality
"""
from __future__ import annotations
import argparse, glob, io, re, sys
from pathlib import Path
from concurrent.futures import ProcessPoolExecutor
from PIL import Image, features

if not features.check("avif"):
    # ponytail: ceiling — modern Pillow wheels bundle libavif (verified: pillow
    # 11+ via uv gives avif=True). A bare/old system Pillow falls here. The
    # named pip package does not exist; the fix is a Pillow wheel >= 11, e.g.
    #   uv venv scripts/landing/.venv && uv pip install --python \
    #     scripts/landing/.venv/bin/python pillow
    # and run this script with scripts/landing/.venv/bin/python.
    sys.exit("This Pillow cannot encode AVIF. Install a Pillow wheel >= 11 "
             "(its bundled libavif provides AVIF; see the comment above).")

from _landings import ASSETS, REPO  # noqa: E402  (after the AVIF gate so a bare Pillow still fails cleanly)

CARD_QUALITY = 45      # measured: -25% without crossing the cards' banding floor
HERO_QUALITY = 55       # measured: -17% on heroes (visible, conservative)
REWRITE_IF_UNDER = 1.0  # AVIF is almost always <= webp; write unless it grows


def background_files() -> list[str]:
    """Every generated full-bleed background (heroes AND bands). The v0ss port wired AVIF
    for both: <picture> for <img> heroes, image-set(type=...) for CSS band textures —
    both mechanisms negotiate, so every bg.webp gets a .avif sidecar."""
    return sorted(str(p) for p in ASSETS.glob("web/*/bg.webp"))


def _avif_data(f: str, q: int) -> bytes:
    buf = io.BytesIO()
    Image.open(f).convert("RGB").save(buf, "AVIF", quality=q)
    return buf.getvalue()


def encode_one(args: tuple[str, int, bool]) -> tuple[str, int, int, str]:
    """Encode f to AVIF@q. Returns (f, webp_bytes, avif_bytes, status).
    status: 'wrote' | 'skipped' | 'noop' (avif >= webp — still written if missing,
    because a wired <source> that 404s breaks the build)."""
    f, q, force = args
    p = Path(f)
    out = p.with_suffix(".avif")
    webp_sz = p.stat().st_size
    if out.exists() and out.stat().st_mtime >= p.stat().st_mtime and not force:
        return f, webp_sz, out.stat().st_size, "skipped"
    data = _avif_data(f, q)
    noop = len(data) >= webp_sz * REWRITE_IF_UNDER
    # if the .avif does NOT exist, we write it anyway even if noop: the wired
    # <Picture> already emits a <source srcset=*.avif> — if the file is missing,
    # the broken-assets check fails and the browser 404s. noop only means "not
    # smaller", not "don't generate". If it exists and --force, also write (user asked).
    out.write_bytes(data)
    return f, webp_sz, len(data), "noop" if noop else "wrote"


def measure(args: tuple[str, int]) -> tuple[str, int, int]:
    """Dry-run: encode in memory, write nothing. Returns (f, webp_bytes, avif_bytes)."""
    f, q = args
    return f, Path(f).stat().st_size, len(_avif_data(f, q))


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--dry-run", action="store_true", help="measure without writing")
    ap.add_argument("--force", action="store_true", help="re-encode existing .avif files")
    ap.add_argument("--cards-q", type=int, default=CARD_QUALITY)
    ap.add_argument("--heroes-q", type=int, default=HERO_QUALITY)
    ap.add_argument("--backgrounds-only", action="store_true",
                    help="skip cards (only backgrounds are wired with <picture>)")
    a = ap.parse_args()

    bgs = background_files()
    cards = [] if a.backgrounds_only else glob.glob(str(ASSETS / "images/**/im-*.webp"), recursive=True)

    jobs = [(f, a.cards_q, a.force) for f in sorted(cards)] + \
           [(f, a.heroes_q, a.force) for f in bgs]

    kb = lambda b: b / 1024
    print(f"CARDS at q{a.cards_q}: {len(cards)} | BACKGROUNDS at q{a.heroes_q}: {len(bgs)}")
    print(f"webp size of those {len(jobs)}: {sum(kb(Path(f).stat().st_size) for f,_,_ in jobs)/1024:.1f} MB")
    print(f"avif on disk already: {sum(1 for f,_,_ in jobs if Path(f).with_suffix('.avif').exists())}")
    if a.dry_run:
        mjobs = [(f, q) for f, q, _ in jobs]
        sw = sa = 0
        with ProcessPoolExecutor() as ex:
            for f, w, av in ex.map(measure, mjobs, chunksize=8):
                sw += w; sa += av
        print(f"AVIF CEILING (nothing written): {sw/1024/1024:.2f} MB webp -> {sa/1024/1024:.2f} MB avif  "
              f"({100*(1-sa/sw):.0f}% off, {(sw-sa)/1024/1024:.2f} MB saved)")
        print("(--dry-run: nothing written. Wiring <picture> is the separate step — see the docstring.)")
        return

    sw = sa = 0.0; wrote = skipped = noop = 0
    with ProcessPoolExecutor() as ex:
        for f, w, av, st in ex.map(encode_one, jobs, chunksize=8):
            sw += w; sa += av
            if st == "wrote": wrote += 1
            elif st == "skipped": skipped += 1
            else: noop += 1
    print(f"\nwrote {wrote} | skipped {skipped} (already optimal) | noop {noop} (AVIF wasn't smaller)")
    print(f"{sw/1024/1024:.2f} MB webp -> {sa/1024/1024:.2f} MB avif  ({100*(1-sa/sw):.0f}% off, {(sw-sa)/1024/1024:.2f} MB saved)")
    print("\nthe .avif files are on disk but NOT wired — not served yet.")


if __name__ == "__main__":
    main()