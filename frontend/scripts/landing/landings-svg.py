#!/usr/bin/env python3
"""Generates multi-layer SVG diagrams (hub + glyph nodes) for landing pages.

Per-node pipeline:
  1. Gemini paints a FLAT black-and-white glyph (no glow, no gradient).
  2. vtracer traces it to a real vector <path>.
  3. The path is composed into a layered SVG alongside the orbit geometry.

Why two steps instead of asking the model for SVG: the diagram's geometry
(angles, ellipses) is exact and a raster model won't reproduce it reliably as a
vector — that's computed here. The glyph is free-form art, so it's generated and
traced. The art is deliberately requested FLAT: tracing a glowing glyph yields
dozens of nested contours (measured: 11-60 paths, heavier than the PNG); flat
gives 1 path. Color does not come from the model — the path is filled with
the brand color from the palette, so the glyph can never drift off-brand.

Glyphs are cached at .cache/landings-glyphs/<page>/gl-<slug>.svg — the second run
makes no API calls. --regen-glyphs forces regeneration.

Usage:
  # the glyph defaults to the label
  python3 scripts/landing/landings-svg.py --page landing --name delivery-orbit --hub ACME \\
      --node STRATEGY --node BUILD --node DEPLOY --node MEASURE:roadmap

  # or describe it explicitly with =
  python3 scripts/landing/landings-svg.py --page landing --name stack --hub ACME \\
      --node "RAG=a lattice of memory nodes" --node "EVALS=a balance scale" \\
      --node "MLOPS:roadmap=interlocking gears" --dry-run

Output: public/assets/landings/svg/<page>/sv-<name>.svg
Palette: scripts/landing/_landings.py

Requires: pip install pillow vtracer  (see scripts/landing/requirements.txt)
"""

from __future__ import annotations

import argparse
import io
import math
import re
import sys
import tempfile
from pathlib import Path

import vtracer
from PIL import Image

from _landings import (
    ASSETS,
    COLORS,
    DEFAULT_MODEL,
    REPO,
    brand,
    find_api_key,
    generate,
    rgba,
)

SVG = ASSETS / "svg"
# OUTSIDE public/: this is a build cache, not an asset. Vite copies public/ verbatim
# into dist/; only the composed diagram (svg/) is public — a glyph is an
# intermediate input.
GLYPHS = REPO / ".cache/landings-glyphs"

# Self-contained geometry — the diagram has no live schematic component to mirror,
# so this is its source of truth.
VIEWBOX_W, VIEWBOX_H = 520, 460
HUB_X, HUB_Y = 260, 230
ORBIT_RX, ORBIT_RY = 195, 162
HUB_RADIUS = 48
CHIP_R = 26  # radius of the circular glyph chip
GLYPH_PX = 32  # glyph box side inside the chip
LABEL_DY = 16  # label offset below the chip

# The SVG renders at max-w-[520px]; on a 375px phone that's 343px -> 0.66x scale.
# An 11px label reads at 7.3px — illegible already at 5 nodes. 16px lands at 10.6px,
# just above the practical floor for UI capitals.
LABEL_PX = 16

# Tracing. TRACE_PX is the weight/detail knob: the glyph is downscaled to this
# side before vectorizing and the path grows fast with it. Measured on a compass
# rose (worst case, all fine hatching): 256px->13KB, 512px->20KB, 1024px->29KB,
# 2048px->59KB. 512 is where detail stops improving to the eye. Simpler glyphs
# come out much lighter.
TRACE_PX = 512
TRACE_THRESHOLD = 128  # white-vs-black cut
GEN_SIZE = "2K"  # ask big, downscale: cleaner edges

FONT = "Inter, system-ui, sans-serif"

# The brand palette mapped onto the diagram, computed from the [brand] config
# (the tint/border alpha ramps are derived from the brand + accent hexes).
D = {
    "on_dark": COLORS["white"],
    "surface": COLORS["panel"],
    "brand": COLORS["brand"],
    "brand_tint": rgba(COLORS["brand"], 0.10),
    "brand_border": rgba(COLORS["brand"], 0.35),
    "roadmap": COLORS["warning"],
    "roadmap_tint": rgba(COLORS["warning"], 0.08),
    "roadmap_border": rgba(COLORS["warning"], 0.34),
    "orbit_ring": "rgba(255, 255, 255, 0.06)",
    "edge_idle": "rgba(255, 255, 255, 0.12)",
}

# The glyph is requested FLAT and colorless — the glow and brand color are applied
# here in SVG, not invented by the model. See the module docstring for why.
GLYPH_PROMPT = "\n".join(
    [
        f"Minimalist UI icon for {brand()['name']}. "
        "A single line-art glyph, flat 2D vector look.",
        "Glyph: {subject}.",
        "Style: FLAT SOLID PURE WHITE strokes on PURE BLACK. Uniform stroke weight, crisp hard "
        "edges, geometric, closed clean shapes. NO glow, NO gradient, NO blur, NO shading, NO "
        "antialiasing halo. Maximum contrast: every pixel is either pure white (#ffffff) or pure "
        "black (#000000).",
        # The glyph renders at ~32px: without this block the model adds fine hatching
        # that turns to mud at that size (measured: hammer and compass rose came out
        # illegible). Demanding aggressive simplification is what makes it usable.
        "Simplicity is the hard requirement: this is a PICTOGRAM, not an illustration. Reduce the "
        "subject to its most recognizable silhouette in the FEWEST possible strokes — think traffic "
        "sign, not engraving. THICK bold strokes. It MUST stay readable at 24 pixels. No fine "
        "hatching, no cross-hatching, no inner detail lines, no texture, no small parts, no "
        "perspective, no depth.",
        "Composition: the glyph is centered on a square 1:1 canvas, fills about 70% of the frame, "
        "generous even margins, balanced silhouette, front-on flat view.",
        "Exclude: no text, no letters, no numbers, no logos, no watermarks, no signatures, "
        "no photorealism, no colour of any kind, no grey tones, no background texture, no frame, "
        "no container, no badge, no circle around the glyph.",
    ]
)

# Self-contained animations: a standalone <img> can't see the app's CSS, so
# tailwind.config.js keyframes can't be reused — the dash-flow here is the same
# gesture as the brand's `beam` animation, rewritten inline.
STYLE = """
    @keyframes fa-net-flow { to { stroke-dashoffset: -26; } }
    @keyframes fa-net-pulse { 0%, 100% { opacity: 0.55; } 50% { opacity: 1; } }
    .fa-net-edge { stroke-dasharray: 5 7; animation: fa-net-flow 2.4s linear infinite; }
    .fa-net-live { animation: fa-net-pulse 2.8s ease-in-out infinite; }
    @media (prefers-reduced-motion: reduce) {
      .fa-net-edge, .fa-net-live { animation: none; }
    }
""".strip("\n")


class Node:
    __slots__ = ("glyph", "label", "live", "paths", "slug", "subject", "x", "y")

    def __init__(self, label: str, live: bool, subject: str, x: float, y: float):
        self.label = label
        self.live = live
        self.subject = subject  # what the model draws
        self.slug = slugify(label)
        self.x = x
        self.y = y
        self.paths = ""  # vector markup, filled in resolve_glyphs()


def slugify(label: str) -> str:
    return re.sub(r"[^a-z0-9]+", "-", label.lower()).strip("-") or "glyph"


def parse_spec(spec: str) -> tuple[str, bool, str]:
    """LABEL[:roadmap][=glyph description] -> (label, live, subject).
    Without `=`, the glyph is drawn from the label itself."""
    head, _, subject = spec.partition("=")
    label, _, status = head.partition(":")
    label = label.strip()
    live = status.strip().lower() != "roadmap"
    return label, live, subject.strip() or label.lower()


def layout_nodes(specs: list[str]) -> list[Node]:
    """--node entries -> a full orbit of positioned Nodes."""
    total = len(specs)
    nodes = []
    for i, spec in enumerate(specs):
        label, live, subject = parse_spec(spec)
        # Starts at top (-90°) and walks clockwise.
        angle = -math.pi / 2 + (2 * math.pi / total) * i
        x = HUB_X + ORBIT_RX * math.cos(angle)
        y = HUB_Y + ORBIT_RY * math.sin(angle)
        nodes.append(Node(label, live, subject, x, y))
    return nodes


def trace(raw: bytes) -> str:
    """Model PNG -> <path> markup on a TRACE_PX canvas."""
    img = Image.open(io.BytesIO(raw)).convert("L").resize((TRACE_PX, TRACE_PX), Image.Resampling.LANCZOS)
    # vtracer's binary mode traces dark regions, so the white glyph is inverted to black-on-white.
    bw = img.point(lambda v: 255 if v < TRACE_THRESHOLD else 0).convert("RGB")
    with tempfile.TemporaryDirectory() as d:
        src, dst = Path(d) / "in.png", Path(d) / "out.svg"
        bw.save(src)
        vtracer.convert_image_to_svg_py(
            str(src), str(dst), colormode="binary", filter_speckle=8, path_precision=1, length_threshold=4.0
        )
        traced = dst.read_text()
    paths = re.findall(r"<path\b[^>]*/>", traced)
    if not paths:
        sys.exit("landings-svg: tracing produced no paths")
    # vtracer writes its own black fill; strip it so the path inherits the brand
    # color from its wrapping <g>.
    return "".join(re.sub(r'\s*fill="[^"]*"', "", p) for p in paths)


def standalone_glyph(paths: str, subject: str) -> str:
    """The cached glyph is a valid SVG on its own, so it can be opened and reviewed."""
    return (
        f'<svg viewBox="0 0 {TRACE_PX} {TRACE_PX}" xmlns="http://www.w3.org/2000/svg" '
        f'role="img" aria-label="{subject}">'
        f'<g fill="{D["brand"]}">{paths}</g></svg>\n'
    )


def resolve_glyphs(nodes: list[Node], page: str, model: str, force: bool) -> int:
    """Ensures every node's glyph (cache -> API -> trace). Returns how many were generated."""
    key = None
    generated = 0
    for n in nodes:
        cached = GLYPHS / page / f"gl-{n.slug}.svg"
        if cached.exists() and not force:
            inner = re.search(r"<g\b[^>]*>(.*)</g>", cached.read_text(), re.S)
            if inner:
                n.paths = inner.group(1)
                continue
        key = key or find_api_key()  # only ask for the key if we're actually going to call
        raw = generate(key, model, GLYPH_PROMPT.format(subject=n.subject), [], "1:1", GEN_SIZE)
        n.paths = trace(raw)
        cached.parent.mkdir(parents=True, exist_ok=True)
        cached.write_text(standalone_glyph(n.paths, n.subject))
        print(f"  ✓ glyph {cached.relative_to(REPO)} ({cached.stat().st_size / 1024:.0f} KB)")
        generated += 1
    return generated


def render_edge(node: Node) -> str:
    if node.live:
        return (
            f'<line x1="{HUB_X}" y1="{HUB_Y}" x2="{node.x:.2f}" y2="{node.y:.2f}" '
            f'class="fa-net-edge" stroke="{D["brand"]}" stroke-width="1.5" stroke-opacity="0.55"/>'
        )
    return (
        f'<line x1="{HUB_X}" y1="{HUB_Y}" x2="{node.x:.2f}" y2="{node.y:.2f}" '
        f'stroke="{D["edge_idle"]}" stroke-width="1.25" stroke-dasharray="3 6"/>'
    )


def render_chip(node: Node) -> str:
    color = D["brand"] if node.live else D["roadmap"]
    fill = D["brand_tint"] if node.live else D["roadmap_tint"]
    stroke = D["brand_border"] if node.live else D["roadmap_border"]
    live_cls = ' class="fa-net-live"' if node.live else ""
    chip = (
        f'<circle cx="{node.x:.2f}" cy="{node.y:.2f}" r="{CHIP_R}" fill="{fill}" stroke="{stroke}"/>'
    )
    if not node.paths:  # no glyph: the plain dot
        return f"<g>{chip}<circle{live_cls} cx=\"{node.x:.2f}\" cy=\"{node.y:.2f}\" r=\"4\" fill=\"{color}\"/></g>"
    s = GLYPH_PX / TRACE_PX
    tx = node.x - GLYPH_PX / 2
    ty = node.y - GLYPH_PX / 2
    glyph = (
        f'<g{live_cls} transform="translate({tx:.2f},{ty:.2f}) scale({s:.5f})" fill="{color}">{node.paths}</g>'
    )
    return f"<g>{chip}{glyph}</g>"


def render_label(node: Node) -> str:
    color = D["brand"] if node.live else D["roadmap"]
    return (
        f'<text x="{node.x:.2f}" y="{node.y + CHIP_R + LABEL_DY:.2f}" text-anchor="middle" '
        f'font-family="{FONT}" font-size="{LABEL_PX}" font-weight="500" fill="{color}">{node.label}</text>'
    )


def layer(name: str, body: str) -> str:
    """A real layer: a <g> with an id plus Inkscape layer semantics, so the SVG opens
    and edits layer-by-layer in a design tool."""
    return (
        f'<g id="layer-{name}" inkscape:groupmode="layer" inkscape:label="{name}">\n'
        f"      {body}\n    </g>"
    )


def build_svg(hub_label: str, nodes: list[Node]) -> str:
    aria = f"{hub_label} diagram: {len(nodes)} nodes orbiting {hub_label}"
    join = "\n      ".join
    orbit = f'<ellipse cx="{HUB_X}" cy="{HUB_Y}" rx="{ORBIT_RX}" ry="{ORBIT_RY}" fill="none" stroke="{D["orbit_ring"]}"/>'
    hub = (
        f'<circle cx="{HUB_X}" cy="{HUB_Y}" r="{HUB_RADIUS}" fill="{D["brand_tint"]}"/>'
        f'<rect x="{HUB_X - 52}" y="{HUB_Y - 22}" width="104" height="44" rx="22" '
        f'fill="{D["surface"]}" stroke="{D["brand_border"]}"/>'
        f'<text x="{HUB_X}" y="{HUB_Y + 6}" text-anchor="middle" font-family="{FONT}" '
        f'font-size="20" font-weight="600" fill="{D["on_dark"]}">{hub_label}</text>'
    )
    layers = "\n    ".join(
        [
            layer("orbit", orbit),
            layer("edges", join(render_edge(n) for n in nodes)),
            layer("glyphs", join(render_chip(n) for n in nodes)),
            layer("labels", join(render_label(n) for n in nodes)),
            layer("hub", hub),
        ]
    )
    return f"""<svg viewBox="0 0 {VIEWBOX_W} {VIEWBOX_H}" xmlns="http://www.w3.org/2000/svg" \
	xmlns:inkscape="http://www.inkscape.org/namespaces/inkscape" role="img" aria-label="{aria}">
  <style>{STYLE}</style>
    {layers}
</svg>
"""


def out_path(page: str, name: str) -> Path:
    return SVG / page / f"sv-{name}.svg"


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--page", required=True, help="page (home, enterprise…) -> subfolder")
    ap.add_argument("--name", required=True, help="diagram (delivery-orbit…) -> sv-<name>.svg")
    ap.add_argument("--hub", default=brand()["name"], help="center node label")
    ap.add_argument(
        "--node", action="append", required=True, dest="nodes",
        help="LABEL[:roadmap][=glyph description] (repeatable, order = clockwise from top); "
        "without `=` the glyph comes from the label",
    )
    ap.add_argument("--model", default=DEFAULT_MODEL)
    ap.add_argument("--no-icons", action="store_true", help="no glyphs: chips and dots only")
    ap.add_argument("--regen-glyphs", action="store_true", help="bust the glyph cache")
    ap.add_argument("--dry-run", action="store_true", help="print the plan without calling the API")
    args = ap.parse_args()

    if len(args.nodes) < 2:
        sys.exit("landings-svg: need at least 2 --node entries")

    nodes = layout_nodes(args.nodes)
    out = out_path(args.page, args.name)

    if args.dry_run:
        print(f"-> {out.relative_to(REPO)}  ({len(nodes)} nodes)")
        for n in nodes:
            cached = GLYPHS / args.page / f"gl-{n.slug}.svg"
            state = "cached" if cached.exists() and not args.regen_glyphs else "TO GENERATE"
            tag = "" if n.live else " [roadmap]"
            print(f"  {n.label:<12}{tag:<11} glyph: {n.subject!r:<32} {state}")
        print(f"--- glyph prompt ---\n{GLYPH_PROMPT.format(subject='<subject>')}")
        return

    if not args.no_icons:
        n_gen = resolve_glyphs(nodes, args.page, args.model, args.regen_glyphs)
        if n_gen:
            print(f"  ({n_gen} new glyph(s), the rest from cache)")

    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(build_svg(args.hub, nodes))
    print(f"✓ {out.relative_to(REPO)} ({out.stat().st_size / 1024:.1f} KB, {len(nodes)} nodes)")


if __name__ == "__main__":
    main()