#!/usr/bin/env python3
"""Generates Open Graph / Twitter share-cards for the landing.

Unlike landings-images.py / landings-bg.py, this script does NOT call Gemini:
it composites each card with PIL from the hero bg.webp the page already has on
disk, using the same 0.88-0.92 scrim language as the site's photo sections — so
legibility never depends on a model rendering text well, which none do
reliably. Deterministic and free: doesn't touch the Gemini/Vertex quota.

Usage:
  python3 scripts/landing/og-share-images.py --all --dry-run
  python3 scripts/landing/og-share-images.py --all
  python3 scripts/landing/og-share-images.py --slug image

Output: public/og-<slug>.jpg (1200x630 — og:image / twitter:card
summary_large_image ratio, 1.905:1). "image" (the default slug) overwrites
the site-wide fallback public/og-image.jpg used by every page that doesn't
pass its own SEOHead `image` prop.

Fonts: Inter (700/500) + JetBrains Mono (500) — fetched once from Google Fonts
and cached in scripts/landing/.fonts/ (gitignored) — no binaries committed.
"""

from __future__ import annotations

import argparse
import re
import sys
import urllib.request
from dataclasses import dataclass
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

from _landings import ASSETS, REPO, brand, colors, manifest

WEB_BG = ASSETS / "web"
OUT_DIR = REPO / "public"
LOGOTYPE = REPO / brand()["logotype"]  # official wordmark (optional; typed fallback otherwise)
FONT_CACHE = Path(__file__).resolve().parent / ".fonts"

W, H = 1200, 630  # og:image / twitter summary_large_image ratio (1.905:1)
MARGIN_X = 72
JPEG_QUALITY = 86

# The brand accent (primary) and the warm counterpoint, from [brand].
def _rgb(hexc: str) -> tuple[int, int, int]:
    h = hexc.lstrip("#")
    return (int(h[0:2], 16), int(h[2:4], 16), int(h[4:6], 16))


ACCENT = {
    "brand": _rgb(colors()["brand"]),
    "accent": _rgb(colors()["accent"]),
}


@dataclass
class Card:
    slug: str  # -> public/og-<slug>.jpg
    bg: str  # -> public/assets/landings/web/<bg>/bg.webp
    eyebrow: str
    headline: str
    accent: str = "brand"


# ponytail: skeleton list — the default carries the anchor hero only. Add one
# Card per page as its heroes get generated (hero= in landings.toml); slug ->
# public/og-<slug>.jpg, bg -> public/assets/landings/web/<bg>/bg.webp.
# Copy/messaging to be defined per page.
CARDS: list[Card] = [
    Card("image", manifest()["anchor"], brand()["name"].upper(), "A calm, dark-tech landing page."),
]

# Google serves a plain .ttf (not woff/woff2/eot) to this Android 2.2 UA —
# different legacy UAs trigger different legacy formats (tested: IE6 -> EOT,
# old Chrome -> WOFF); this one gets real TrueType. Standard technique for
# scripts that need the font file itself, not a stylesheet.
LEGACY_UA = "Mozilla/5.0 (Linux; U; Android 2.2) AppleWebKit/533.1 (KHTML, like Gecko) Version/4.0 Mobile Safari/533.1"
FONT_URL_RE = re.compile(r"url\((https://fonts\.gstatic\.com/[^)]+\.ttf)\)\s*format\('truetype'\)")


def _fetch_font(css_family_query: str, cache_name: str) -> Path:
    dest = FONT_CACHE / cache_name
    if dest.exists():
        return dest
    FONT_CACHE.mkdir(parents=True, exist_ok=True)
    css_url = f"https://fonts.googleapis.com/css2?family={css_family_query}&display=swap"
    req = urllib.request.Request(css_url, headers={"User-Agent": LEGACY_UA})
    with urllib.request.urlopen(req, timeout=30) as res:
        css = res.read().decode()
    m = FONT_URL_RE.search(css)
    if not m:
        sys.exit(f"og-share-images: no .ttf URL resolved for {css_family_query} — got:\n{css[:300]}")
    with urllib.request.urlopen(m.group(1), timeout=30) as res:
        dest.write_bytes(res.read())
    return dest


def load_fonts() -> dict[str, ImageFont.FreeTypeFont]:
    # Typography is Inter (headings 700/600, body/UI 400); the footer/mark stays mono.
    inter_bold = _fetch_font("Inter:wght@700", "Inter-Bold.ttf")
    inter_medium = _fetch_font("Inter:wght@500", "Inter-Medium.ttf")
    jetbrains_mono = _fetch_font("JetBrains+Mono:wght@500", "JetBrainsMono-Medium.ttf")
    return {
        "wordmark": ImageFont.truetype(str(inter_bold), 30),
        "eyebrow": ImageFont.truetype(str(inter_medium), 21),
        "footer": ImageFont.truetype(str(jetbrains_mono), 15),
        "headline_path": str(inter_bold),
    }


def _tracked_text(draw: ImageDraw.ImageDraw, xy: tuple[int, int], text: str,
                   font: ImageFont.FreeTypeFont, fill, tracking: float) -> int:
    """Draws text with manual letter-spacing (Pillow has no native support);
    returns the total width drawn."""
    x, y = xy
    start_x = x
    for ch in text:
        draw.text((x, y), ch, font=font, fill=fill)
        w = draw.textlength(ch, font=font)
        x += w + tracking
    return int(x - start_x)


def _wrap(draw: ImageDraw.ImageDraw, text: str, font: ImageFont.FreeTypeFont, max_width: int) -> list[str]:
    words = text.split(" ")
    lines: list[str] = []
    cur = ""
    for word in words:
        trial = f"{cur} {word}".strip()
        if draw.textlength(trial, font=font) <= max_width or not cur:
            cur = trial
        else:
            lines.append(cur)
            cur = word
    if cur:
        lines.append(cur)
    return lines


def _headline_font(path: str, text: str, draw: ImageDraw.ImageDraw, max_width: int, max_lines: int = 3) -> tuple[ImageFont.FreeTypeFont, list[str]]:
    """Starts large and shrinks until it wraps within max_lines inside the
    content width."""
    for size in (72, 64, 58, 52, 46, 40):
        font = ImageFont.truetype(path, size)
        lines = _wrap(draw, text, font, max_width)
        if len(lines) <= max_lines:
            return font, lines
    return font, lines  # noqa: F821 — last attempt, best effort


def _scrim(size: tuple[int, int]) -> Image.Image:
    """Vertical transparent->dark gradient, the same 0.88-0.92 the rest of the
    site's photo scrims use."""
    w, h = size
    grad = Image.new("L", (1, h), color=0)
    for y in range(h):
        t = y / (h - 1)
        # Curve: near-transparent at top, ~0.90 opaque from ~55% down.
        if t < 0.30:
            a = 0
        elif t < 0.55:
            a = int(255 * ((t - 0.30) / 0.25) * 0.55)
        else:
            a = int(255 * (0.55 + 0.35 * ((t - 0.55) / 0.45)))
        grad.putpixel((0, y), min(a, 235))
    alpha = grad.resize((w, h))
    overlay = Image.new("RGBA", (w, h), _rgb(colors()["base"]) + (255,))  # brand base
    overlay.putalpha(alpha)
    return overlay


def _crop_to_ratio(img: Image.Image, ratio: float) -> Image.Image:
    w, h = img.size
    if w / h > ratio:
        new_w = int(round(h * ratio))
        left = (w - new_w) // 2
        return img.crop((left, 0, left + new_w, h))
    new_h = int(round(w / ratio))
    top = (h - new_h) // 2
    return img.crop((0, top, w, top + new_h))


def build_card(card: Card, fonts: dict) -> Image.Image:
    bg_path = WEB_BG / card.bg / "bg.webp"
    if not bg_path.exists():
        sys.exit(f"og-share-images: missing hero background {bg_path.relative_to(REPO)}")
    bg = Image.open(bg_path).convert("RGB")
    bg = _crop_to_ratio(bg, W / H).resize((W, H), Image.Resampling.LANCZOS)

    canvas = bg.convert("RGBA")
    canvas = Image.alpha_composite(canvas, _scrim((W, H)))
    draw = ImageDraw.Draw(canvas)
    accent = ACCENT.get(card.accent, ACCENT["brand"])
    wordmark_text = brand()["name"].upper()

    # Wordmark, top-left: the official logotype composited; typed brand name
    # fallback in the brand color if the PNG is missing.
    if LOGOTYPE.exists():
        wm = Image.open(LOGOTYPE).convert("RGBA")
        wm_h = 40
        wm = wm.resize((int(wm.width * wm_h / wm.height), wm_h), Image.Resampling.LANCZOS)
        canvas.alpha_composite(wm, (MARGIN_X, 40))
    else:
        _tracked_text(draw, (MARGIN_X, 48), wordmark_text, fonts["wordmark"], (*ACCENT["brand"], 235), tracking=1.5)

    # Content block, bottom-anchored.
    content_w = W - 2 * MARGIN_X
    headline_font, lines = _headline_font(fonts["headline_path"], card.headline, draw, content_w)
    line_h = int(headline_font.size * 1.18)
    block_h = len(lines) * line_h
    eyebrow_y = H - 64 - block_h - 40
    headline_y0 = eyebrow_y + 34

    # Small accent rule above the eyebrow — a quiet visual tell of the brand accent
    # even before the text is read.
    draw.rectangle([MARGIN_X, eyebrow_y - 18, MARGIN_X + 44, eyebrow_y - 14], fill=(*accent, 255))

    _tracked_text(draw, (MARGIN_X, eyebrow_y), card.eyebrow.upper(), fonts["eyebrow"], (*accent, 255), tracking=1.8)

    y = headline_y0
    for line in lines:
        draw.text((MARGIN_X, y), line, font=headline_font, fill=(255, 255, 255, 255))
        y += line_h

    # Brand mark, bottom-right — quiet anchor.
    footer = brand()["name"]
    fw = draw.textlength(footer, font=fonts["footer"])
    draw.text((W - MARGIN_X - fw, H - 44), footer, font=fonts["footer"], fill=(255, 255, 255, 130))

    return canvas.convert("RGB")


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--slug", help="generate a single card by slug")
    ap.add_argument("--all", action="store_true", help="generate all cards")
    ap.add_argument("--dry-run", action="store_true", help="plan only, no network or disk writes")
    args = ap.parse_args()

    if not args.slug and not args.all:
        sys.exit("og-share-images: pass --slug <slug> or --all")

    targets = CARDS if args.all else [c for c in CARDS if c.slug == args.slug]
    if args.slug and not targets:
        sys.exit(f"og-share-images: unknown slug {args.slug!r} — options: {[c.slug for c in CARDS]}")

    if args.dry_run:
        for c in targets:
            out = OUT_DIR / f"og-{c.slug}.jpg"
            print(f"  {out.relative_to(REPO)}  <- {c.bg}/bg.webp  accent={c.accent}")
            print(f"    eyebrow: {c.eyebrow}")
            print(f"    headline: {c.headline}")
        return

    fonts = load_fonts()
    for c in targets:
        img = build_card(c, fonts)
        out = OUT_DIR / f"og-{c.slug}.jpg"
        img.save(out, "JPEG", quality=JPEG_QUALITY)
        print(f"✓ {out.relative_to(REPO)} ({out.stat().st_size / 1024:.0f} KB, {img.size[0]}x{img.size[1]})")


if __name__ == "__main__":
    main()
