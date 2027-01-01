#!/usr/bin/env python3
"""Generate the landing app's isotype/favicon asset set from the canonical isotype master.

Single source of truth: the isotype path in landings.toml [brand] (`isotype`).
Run from the repo root:  python3 scripts/landing/gen-brand-icons.py
"""
from __future__ import annotations

import sys
from pathlib import Path

from PIL import Image

from _landings import REPO, brand, colors

SOURCE = REPO / brand()["isotype"]
# Brand icons ship under public/ (Vite copies them verbatim into dist/).
PUBLIC = REPO / "public"

# The brand canvas (the [brand] `base`). iOS flattens alpha to black on the
# touch icon, so it gets composited instead of shipped transparent.
_C = colors()["base"].lstrip("#")
CANVAS = (int(_C[0:2], 16), int(_C[2:4], 16), int(_C[4:6], 16))

FAVICON_ICO_SIZES = [(16, 16), (32, 32), (48, 48)]
# Square icon ladder; the sizes here are pinned by the favicon/webmanifest references.
LADDER: list[tuple[str, int]] = [
    ("icons/icon-16.png", 16),
    ("icons/icon-32.png", 32),
    ("icons/icon-48.png", 48),
    ("icons/icon-192.png", 192),
    ("icons/icon-512.png", 512),
]
# Shipped set: the ladder plus the touch icon. iOS flattens alpha to black on
# the touch icon (see on_canvas), so it is composited to LADDER-independent 180.
EXPECTED: dict[str, int] = dict(LADDER) | {"icons/apple-touch-icon.png": 180}


def load_square(path: Path) -> Image.Image:
    """Trim transparent margins, then pad to a centered square so no resize distorts."""
    img = Image.open(path).convert("RGBA")
    bbox = img.getchannel("A").getbbox()
    if bbox:
        img = img.crop(bbox)
    side = max(img.size)
    square = Image.new("RGBA", (side, side), (0, 0, 0, 0))
    square.paste(img, ((side - img.width) // 2, (side - img.height) // 2))
    return square


def scaled(master: Image.Image, size: int) -> Image.Image:
    return master.resize((size, size), Image.Resampling.LANCZOS)


def on_canvas(img: Image.Image) -> Image.Image:
    bg = Image.new("RGBA", img.size, CANVAS + (255,))
    return Image.alpha_composite(bg, img).convert("RGB")


def main() -> int:
    if not SOURCE.exists():
        print(f"missing source: {SOURCE}", file=sys.stderr)
        return 1

    master = load_square(SOURCE)
    print(f"source {SOURCE.name} -> master square {master.size}")

    (PUBLIC / "icons").mkdir(parents=True, exist_ok=True)

    # Icon ladder (alpha preserved). The touch icon is composited onto the
    # canvas; favicon.ico packs the 16/32/48 tiers.
    for rel, size in LADDER:
        scaled(master, size).save(PUBLIC / rel, "PNG", optimize=True)
    on_canvas(scaled(master, 180)).save(
        PUBLIC / "icons/apple-touch-icon.png", "PNG", optimize=True
    )
    scaled(master, 256).save(
        PUBLIC / "favicon.ico", "ICO", sizes=FAVICON_ICO_SIZES
    )

    verify()
    print("ok")
    return 0


def verify() -> None:
    """Fails loudly if an output is missing, non-square, or the wrong size."""
    for rel, size in EXPECTED.items():
        path = PUBLIC / rel
        assert path.exists(), f"{rel} not generated"
        with Image.open(path) as img:
            assert img.width == img.height, f"{rel} not square: {img.size}"
            assert img.width == size, f"{rel} is {img.width}px, expected {size}"
    with Image.open(PUBLIC / "favicon.ico") as ico:
        assert (16, 16) in ico.info["sizes"], "favicon.ico missing 16x16"


if __name__ == "__main__":
    raise SystemExit(main())
