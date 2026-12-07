#!/usr/bin/env python3
"""Recompress already-generated landing assets in place - no regeneration, no API.

Policy (measured with the reference implementation):

- Bands (full-bleed backgrounds seen under a scrim): WebP q35. Under the scrim
  the difference is imperceptible and the file shrinks about 37%.
- Cards (key-art seen at 100%): WebP q65. Imperceptible at full size, about 9%
  smaller; the heaviest outliers stay acceptable.
- Heroes (the most visible image on a page): not touched. Lowering the quality
  saves a few dozen KB and degrades the image every visitor looks at first.

Idempotent: a file is rewritten only when the new version is under 97% of the
current one, so re-running never compounds loss.

Safe only before deploy: assets under public/ are served without a content hash,
so overwriting a live file leaves cached visitors on the old one. Run it before
merging or deploying, never against production.

Usage: python3 scripts/landing/landings-optimize.py [--dry-run]
"""

from __future__ import annotations

import glob
import io
import re
import sys
import tomllib
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

from PIL import Image

from _landings import ASSETS, MANIFEST

BAND_QUALITY = 35
CARD_QUALITY = 65
REWRITE_IF_UNDER = 0.97


def manifest() -> dict:
    return tomllib.loads(MANIFEST.read_text())


def band_names(man: dict) -> set[str]:
    out: set[str] = set()
    for cfg in man["pages"].values():
        for band in cfg.get("bands", {}):
            suffix = band if re.search(r"-v\d+$", band) else f"{band}-v1"
            out.add(f"{cfg['prefix']}-{suffix}")
    return out


def hero_names(man: dict) -> set[str]:
    return {cfg["hero"] for cfg in man["pages"].values() if cfg.get("hero")}


def recompress(job: tuple[str, int]) -> tuple[str, float, float, bool]:
    """Encode at quality q; write only when smaller. Returns (path, before, after, wrote)."""
    path, quality = job
    p = Path(path)
    before = p.stat().st_size
    buf = io.BytesIO()
    Image.open(path).convert("RGB").save(buf, "WEBP", quality=quality, method=6)
    data = buf.getvalue()
    wrote = len(data) < before * REWRITE_IF_UNDER
    if wrote:
        p.write_bytes(data)
    return path, before / 1024, (len(data) if wrote else before) / 1024, wrote


def main() -> None:
    dry = "--dry-run" in sys.argv
    man = manifest()
    bands_set, heroes_set = band_names(man), hero_names(man)
    assert not (bands_set & heroes_set), "a hero is classified as a band"

    bands = [
        (f, BAND_QUALITY)
        for f in glob.glob(str(ASSETS / "web" / "*" / "bg.webp"))
        if Path(f).parent.name in bands_set
    ]
    cards = [
        (f, CARD_QUALITY)
        for f in glob.glob(str(ASSETS / "images" / "**" / "im-*.webp"), recursive=True)
    ]
    jobs = bands + cards
    kb = lambda f: Path(f).stat().st_size / 1024
    print(
        f"bands q{BAND_QUALITY}: {len(bands)} | cards q{CARD_QUALITY}: {len(cards)} "
        f"| heroes: untouched ({len(heroes_set)})"
    )
    print(f"current weight of those {len(jobs)}: {sum(kb(f) for f, _ in jobs) / 1024:.1f} MB")
    if dry:
        print("(--dry-run: nothing written)")
        return

    saved_before = saved_after = 0.0
    wrote = 0
    with ProcessPoolExecutor() as ex:
        for _f, before, after, w in ex.map(recompress, jobs, chunksize=8):
            saved_before += before
            saved_after += after
            wrote += w
    print(f"rewritten {wrote}/{len(jobs)} (the rest was already optimal)")
    if saved_before:
        print(
            f"{saved_before / 1024:.2f} MB -> {saved_after / 1024:.2f} MB "
            f"({100 * (1 - saved_after / saved_before):.0f}% smaller, "
            f"{(saved_before - saved_after) / 1024:.2f} MB)"
        )


if __name__ == "__main__":
    main()
