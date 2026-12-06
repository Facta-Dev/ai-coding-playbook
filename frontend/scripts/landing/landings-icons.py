#!/usr/bin/env python3
"""Generates transparent landing-page icons with Gemini image models.

Usage:
  python3 scripts/landing/landings-icons.py "a compass rose" --page home --name strategy
  python3 scripts/landing/landings-icons.py "interlocking gears" --page services --name automation --n 2
  python3 scripts/landing/landings-icons.py "..." --page home --name connect --dry-run

Output: public/assets/landings/icons/<page>/ic-<name>.png
The model paints a brand-color glyph on pure black; black becomes transparency
(alpha = max(R,G,B)) — perfect for glow icons on the dark UI.

Auth and palette: scripts/landing/_landings.py
"""

from __future__ import annotations

import argparse
import io
from pathlib import Path

from PIL import Image, ImageChops

from _landings import (
    ASSETS,
    COLORS,
    DEFAULT_MODEL,
    EXCLUDE_WARM,
    REPO,
    SIZES,
    brand,
    find_api_key,
    generate,
    report,
    variant_path,
)

ICONS = ASSETS / "icons"

# Icon chips are ~38-44 CSS px; 128px covers 2-3x retina at a few KB each.
ICON_PX = 128

# Block-ordered prompt, same order as landings-bg.py:
# format -> scene -> style -> palette -> composition -> exclusions.
HEADER = (
    f"Minimalist UI icon for {brand()['name']}. "
    "A single glowing line-art glyph, flat 2D vector look."
)
STYLE = (
    "Style: thin luminous strokes with a subtle outer glow, crisp and geometric, "
    "no 3D render, no frame, no container, no badge, no circle around the glyph."
)
# Own palette block: the glyph sits on pure black so alpha can be keyed out, so
# this does not reuse PALETTE_PROMPT (which describes a painted scene).
PALETTE = (
    f"Palette: luminous brand color ({COLORS['brand']}) and cool white ({COLORS['white']}) strokes "
    "on a PURE BLACK (#000000) background — the background must be solid black."
)
COMPOSITION = (
    "Composition: the glyph is centered on a square 1:1 canvas, fills about 70% "
    "of the frame, generous even margins, balanced silhouette."
)
EXCLUDE = (
    f"Exclude: no text, no letters, no numbers, no logos, no watermarks, "
    f"no photorealism, no background texture, no gradient or glow in the background — "
    f"only the glyph glows, the background stays pure black; {EXCLUDE_WARM}."
)


def build_prompt(subject: str) -> str:
    return "\n".join([HEADER, f"Glyph: {subject}.", STYLE, PALETTE, COMPOSITION, EXCLUDE])


def to_transparent(raw: bytes, out: Path) -> None:
    img = Image.open(io.BytesIO(raw)).convert("RGBA")
    alpha = img.getchannel("A")
    if alpha.getextrema()[0] == 255:  # no real alpha -> key out black
        r, g, b = img.convert("RGB").split()
        alpha = ImageChops.lighter(ImageChops.lighter(r, g), b)
        # ponytail: alpha = max(RGB) without unpremultiply — perfect on dark UI;
        # if one day they go on a light background, divide RGB by alpha here.
        alpha = alpha.point(lambda a: 0 if a < 8 else a)  # kill near-black noise
        img.putalpha(alpha)
    img.thumbnail((ICON_PX, ICON_PX), Image.Resampling.LANCZOS)
    # 64-color palette: ~60% lighter, invisible at 26px
    img = img.quantize(64, method=Image.Quantize.FASTOCTREE)
    out.parent.mkdir(parents=True, exist_ok=True)
    img.save(out, "PNG", optimize=True)


def out_path(page: str, name: str, i: int, n: int) -> Path:
    return variant_path(ICONS / page, f"ic-{name}", "png", i, n)


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("prompt", help="glyph description")
    ap.add_argument("--page", required=True, help="page (home, services…) -> subfolder")
    ap.add_argument("--name", required=True, help="icon (strategy, connect…) -> ic-<name>.png")
    ap.add_argument("--n", type=int, default=1, help="variants")
    ap.add_argument("--model", default=DEFAULT_MODEL)
    ap.add_argument("--size", default="1K", choices=SIZES)
    ap.add_argument("--dry-run", action="store_true", help="print the plan without calling the API")
    args = ap.parse_args()

    if args.dry_run:
        for i in range(args.n):
            rel = out_path(args.page, args.name, i, args.n).relative_to(REPO)
            print(f"  {rel}  (1:1, {args.size} -> {ICON_PX}px transparent png)")
        print(f"--- prompt ---\n{build_prompt(args.prompt)}")
        return

    key = find_api_key()
    for i in range(args.n):
        out = out_path(args.page, args.name, i, args.n)
        raw = generate(key, args.model, build_prompt(args.prompt), [], "1:1", args.size)
        to_transparent(raw, out)
        report(out)


if __name__ == "__main__":
    main()