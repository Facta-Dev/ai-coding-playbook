#!/usr/bin/env python3
"""Generates compressed landing-page backgrounds with Gemini image models.

Usage:
  python3 scripts/landing/landings-bg.py "grid of abstract data" --name pricing --target mobile --n 2
  python3 scripts/landing/landings-bg.py "..." --name hero --dry-run

Output: public/assets/landings/{web,mobile}/<name>/bg.webp
Served by Vite at /assets/landings/web/<name>/bg.webp — no copy step.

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

# Per target: (aspect ratio sent to the API, final longest side in px after compression)
TARGETS: dict[str, tuple[str, int]] = {"web": ("16:9", 1920), "mobile": ("9:16", 1280)}
# WebP q72 is ~56% lighter than JPEG q80 at equal quality and nginx already serves
# it. On an LCP asset that is the biggest lever available.
# q72 banded on dark gradients (WebP's worst case), washing out the slate texture;
# q86 kills the banding and still beats the JPEG baseline of's JPEG q80.
WEBP_QUALITY = 86

# Block-ordered prompt, in the order image models respond to best:
# format -> scene -> palette -> composition -> lighting -> quality -> exclusions.
HEADER = {
    "web": (
        "3D render / digital matte painting, wide 16:9 horizontal landing-page background "
        f"for {brand()['name']}."
    ),
    "mobile": (
        "3D render / digital matte painting, vertical 9:16 mobile landing-page background "
        f"for {brand()['name']}."
    ),
}
COMPOSITION = {
    "web": (
        "Composition: extreme long shot, wide establishing framing with no single sharp focal "
        "subject; soft focus, shallow depth of field, gently blurred and evenly distributed "
        "detail so the frame stays calm from edge to edge."
    ),
    "mobile": (
        "Composition: tall vertical framing, gradient flowing top-to-bottom, soft focus, "
        "shallow depth of field, no single sharp focal subject; keep the upper third and center "
        "calm and low-detail so overlaid text stays legible, denser detail pushed toward the "
        "bottom edge."
    ),
}
LIGHTING = (
    "Lighting: soft volumetric glow, diffuse cool backlighting, low-key but not black-crushed, "
    "no harsh highlights or hard shadows — overall low contrast so white text stays readable "
    "when placed on top."
)
QUALITY = "Quality: 4k, highly detailed texture, smooth gradients, cinematic but restrained."
# EXCLUDE states the positive opposite as well as negating: models ignore generic
# negatives and obey the positive opposite (measured here — "no frame" did nothing,
# "full bleed" worked; "no text" alone didn't stop it from writing a brand name on a plane).
# It closes with a positive color lock so the frame stays brand-dominant on slate,
# never cool-cast.
EXCLUDE = (
    "Exclude: no text, no letters, no numbers, no logos, no watermarks, no signatures, "
    "no readable UI, no people or faces in sharp focus, no busy clutter, "
    "no pure-white or pure-black clipping. Keep it calm and brand-dominant on slate, "
    "brand-color-dominant — no gold-dominant wash, no neon, no flat cyan or violet cast."
)


def build_prompt(target: str, subject: str, has_refs: bool) -> str:
    return "\n".join(
        [
            HEADER[target],
            f"Scene: {subject}.",
            palette_prompt(has_refs, restrained=True),
            COMPOSITION[target],
            LIGHTING,
            QUALITY,
            EXCLUDE,
        ]
    )


def compress(raw: bytes, max_px: int, out: Path) -> None:
    img = Image.open(io.BytesIO(raw)).convert("RGB")
    img.thumbnail((max_px, max_px), Image.Resampling.LANCZOS)  # never upscales
    out.parent.mkdir(parents=True, exist_ok=True)
    img.save(out, "WEBP", quality=WEBP_QUALITY, method=6)


def out_path(target: str, name: str, i: int, n: int) -> Path:
    return variant_path(ASSETS / target / name, "bg", "webp", i, n)


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("prompt", help="background description")
    ap.add_argument("--name", required=True, help="page URL segment (home, enterprise…) -> <target>/<name>/bg.webp")
    ap.add_argument("--target", choices=[*TARGETS, "both"], default="both")
    ap.add_argument("--n", type=int, default=1, help="variants per target")
    ap.add_argument("--model", default=DEFAULT_MODEL)
    ap.add_argument("--size", default="1K", choices=SIZES)
    ap.add_argument(
        "--ref", action="append", type=Path,
        help="style reference image (repeatable); default: the anchor",
    )
    ap.add_argument("--no-ref", action="store_true", help="no style references")
    ap.add_argument("--dry-run", action="store_true", help="print the plan without calling the API")
    args = ap.parse_args()

    ref_paths = resolve_refs(args.ref, args.no_ref)
    targets = list(TARGETS) if args.target == "both" else [args.target]

    if args.dry_run:
        print(f"refs: {[str(p.relative_to(ASSETS)) if p.is_relative_to(ASSETS) else p.name for p in ref_paths]}")
        for t in targets:
            aspect, max_px = TARGETS[t]
            for i in range(args.n):
                rel = out_path(t, args.name, i, args.n).relative_to(REPO)
                print(f"  {rel}  ({aspect}, {args.size} -> <={max_px}px, webp q{WEBP_QUALITY})")
            print(f"--- prompt [{t}] ---\n{build_prompt(t, args.prompt, bool(ref_paths))}")
        return

    key = find_api_key()
    refs = [image_part(p) for p in ref_paths]
    for t in targets:
        aspect, max_px = TARGETS[t]
        for i in range(args.n):
            out = out_path(t, args.name, i, args.n)
            raw = generate(key, args.model, build_prompt(t, args.prompt, bool(refs)), refs, aspect, args.size)
            compress(raw, max_px, out)
            report(out)


if __name__ == "__main__":
    main()