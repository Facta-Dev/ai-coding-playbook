#!/usr/bin/env python3
"""Generates conceptual key-art for landing-page feature cards with Gemini image models.

Usage:
  python3 scripts/landing/landings-images.py "scattered points of light converging" --page landing --name ingest
  python3 scripts/landing/landings-images.py "a sound-wave of light breathing" --page landing --name call --n 2
  python3 scripts/landing/landings-images.py "..." --page landing --name push --dry-run

Output: public/assets/landings/images/<page>/im-<name>.webp
Single image per card (no web/mobile split — CSS handles responsive).

Sibling to scripts/landing/landings-bg.py (full-page backgrounds).
Auth and palette: scripts/landing/_landings.py
"""

from __future__ import annotations

import argparse
import io
from pathlib import Path

from PIL import Image

from _landings import (
    ASSETS,
    DEFAULT_MODEL,
    EXCLUDE_WARM,
    REPO,
    SIZES,
    brand,
    find_api_key,
    generate,
    image_part,
    palette_prompt,
    report,
    resolve_refs,
    variant_path,
)

IMAGES = ASSETS / "images"

# 3:2 is the closest supported cinematic ratio; the card crops via CSS if needed.
# The API has no 10:4 (2.5:1): we request 3:2 and center-crop to the requested
# ratio via --aspect. The centered subject survives the crop (same principle as
# the card image's object-fit: cover).
ASPECT = "3:2"
TARGET_PX = 1200  # covers cards at 2x retina
WEBP_QUALITY = 80  # target ~50 KB, <=70 KB each


def _parse_ratio(aspect: str) -> float | None:
    """"10:4" -> 2.5; empty/malformed strings -> None (no crop)."""
    try:
        w, h = aspect.split(":")
        ratio = float(w) / float(h)
    except (ValueError, ZeroDivisionError):
        return None
    return ratio if ratio > 0 else None


def _crop_to_ratio(img: Image.Image, ratio: float) -> Image.Image:
    """Center-crop to the requested ratio. Only shrinks the overflowing dimension."""
    w, h = img.size
    if abs(w / h - ratio) < 1e-3:
        return img
    if w / h > ratio:  # too wide -> crop width
        new_w = int(round(h * ratio))
        left = (w - new_w) // 2
        return img.crop((left, 0, left + new_w, h))
    new_h = int(round(w / ratio))  # too tall -> crop height
    top = (h - new_h) // 2
    return img.crop((0, top, w, top + new_h))

# Block-ordered prompt, same order as landings-bg.py:
# format -> scene -> style -> palette -> composition -> lighting -> quality -> exclusions.
HEADER = (
    "Conceptual editorial key-art for a feature card — a small cinematic image that "
    f"sits at the TOP of a dark UI card for {brand()['name']}. "
    "Horizontal 3:2 framing, digital matte painting / restrained 3D render."
)
STYLE = (
    "Style: calm dark-tech cinematic look — a single abstract concept emerges from the dark "
    "slate field, sculpted by soft brand-color light; painterly matte texture. NOT a product photo, "
    "NOT a UI screenshot or dashboard, NOT a flat line-icon on black."
)
COMPOSITION = (
    "Composition: one clear conceptual subject, centered medium shot; keep the frame edges "
    "dark and the LOWER third calm and near-black so the image dissolves into the dark card "
    "beneath it; shallow depth of field, no hard focal clutter."
)
LIGHTING = (
    "Lighting: soft volumetric glow, brand-color rim light over a deep slate backlight, "
    "low-key and low-contrast, no harsh highlights, no pure-white blowout, subtle warm ambient haze."
)
QUALITY = "Quality: crisp 4k, smooth gradients, cinematic but restrained, clean (no noise or grain)."
EXCLUDE = (
    f"Exclude: no text, no letters, no numbers, no logos, no watermarks, no signatures, "
    f"no UI chrome, no screenshots, no buttons or charts, no flat icon-on-black, "
    f"no people or faces in sharp focus, no bright or white backgrounds, no frame or border, "
    f"no pure-white or pure-black clipping; {EXCLUDE_WARM}."
)


def build_prompt(subject: str, has_refs: bool) -> str:
    return "\n".join(
        [HEADER, f"Scene: {subject}.", STYLE, palette_prompt(has_refs), COMPOSITION, LIGHTING, QUALITY, EXCLUDE]
    )


def compress(raw: bytes, out: Path, ratio: float | None = None) -> None:
    img = Image.open(io.BytesIO(raw)).convert("RGB")
    img.thumbnail((TARGET_PX, TARGET_PX), Image.Resampling.LANCZOS)  # never upscales
    if ratio:  # crop to the requested ratio AFTER the thumbnail (1200px longest side)
        img = _crop_to_ratio(img, ratio)
    out.parent.mkdir(parents=True, exist_ok=True)
    img.save(out, "WEBP", quality=WEBP_QUALITY, method=6)


def out_path(page: str, name: str, i: int, n: int) -> Path:
    return variant_path(IMAGES / page, f"im-{name}", "webp", i, n)


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("prompt", help="card concept description")
    ap.add_argument("--page", required=True, help="page (home, enterprise…) -> subfolder")
    ap.add_argument("--name", required=True, help="card (rag, strategy…) -> im-<name>.webp")
    ap.add_argument("--n", type=int, default=1, help="variants")
    ap.add_argument("--model", default=DEFAULT_MODEL)
    ap.add_argument("--size", default="1K", choices=SIZES)
    ap.add_argument(
        "--aspect", default=ASPECT,
        help=f"output ratio (center-crop); default {ASPECT}. E.g. 10:4 -> 1200x480",
    )
    ap.add_argument(
        "--ref", action="append", type=Path,
        help="style reference image (repeatable); default: the hero anchor",
    )
    ap.add_argument("--no-ref", action="store_true", help="no style references")
    ap.add_argument("--dry-run", action="store_true", help="print the plan without calling the API")
    args = ap.parse_args()

    ref_paths = resolve_refs(args.ref, args.no_ref)
    ratio = _parse_ratio(args.aspect)

    if args.dry_run:
        print(f"refs: {[str(p.relative_to(ASSETS)) if p.is_relative_to(ASSETS) else p.name for p in ref_paths]}")
        for i in range(args.n):
            rel = out_path(args.page, args.name, i, args.n).relative_to(REPO)
            print(f"  {rel}  ({args.aspect}, {args.size} -> <={TARGET_PX}px, webp q{WEBP_QUALITY})")
        print(f"--- prompt ---\n{build_prompt(args.prompt, bool(ref_paths))}")
        return

    key = find_api_key()
    refs = [image_part(p) for p in ref_paths]
    for i in range(args.n):
        out = out_path(args.page, args.name, i, args.n)
        raw = generate(key, args.model, build_prompt(args.prompt, bool(refs)), refs, ASPECT, args.size)
        compress(raw, out, ratio)
        report(out)


if __name__ == "__main__":
    main()