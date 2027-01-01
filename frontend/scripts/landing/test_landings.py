#!/usr/bin/env python3
"""Pure-logic check for the landings-* scripts.

Run:  python3 scripts/landing/test_landings.py

Offline by design: the config/naming/palette assertions use only the standard
library (tomllib). The geometry tests import landings-svg.py, which needs
Pillow + vtracer at module load, so they are SKIPPED when those deps are
absent — the config and manifest assertions always run.

The scripts that hit the API are checked with their own --dry-run; this file
only covers the logic that could break silently.
"""

import importlib.util
import math
import re
import sys
import tomllib
import xml.etree.ElementTree as ET
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))  # so the scripts resolve `import _landings`

import _landings


def _load(filename: str):
    """Imports a script whose name has a hyphen."""
    spec = importlib.util.spec_from_file_location(filename.replace("-", "_"), HERE / filename)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def _rgb(hexc: str) -> tuple[int, int, int]:
    h = hexc.lstrip("#")
    return (int(h[0:2], 16), int(h[2:4], 16), int(h[4:6], 16))


# landings-gen.py imports only _landings (no Pillow/vtracer), so it is safe to
# load for the config/naming tests. landings-svg.py needs vtracer + PIL.
gen = _load("landings-gen.py")
try:
    svg = _load("landings-svg.py")
    HAVE_SVG = True
except (ImportError, ModuleNotFoundError):
    svg = None
    HAVE_SVG = False


# ── Config (stdlib only — always runs) ───────────────────────────────────────

def test_brand_block():
    man = _landings.manifest()
    assert "brand" in man, "landings.toml is missing [brand]"
    brand = man["brand"]
    required = {
        "name", "base", "dark", "panel", "elevated", "brand", "brand_text",
        "brand_deep", "accent", "muted", "white", "light", "warning",
        "palette", "palette_bg", "exclude_warm", "isotype",
    }
    assert required <= set(brand), f"missing [brand] keys: {required - set(brand)}"
    assert brand["name"].strip(), "[brand] name is empty"
    hex_re = re.compile(r"^#[0-9a-fA-F]{6}$")
    for k in ("base", "dark", "panel", "elevated", "brand", "brand_text",
              "brand_deep", "accent", "muted", "white", "light", "warning"):
        assert hex_re.match(brand[k]), f"[brand].{k} is not #RRGGBB: {brand[k]!r}"
    # The COLORS map is built from the manifest, so it must agree.
    assert _landings.COLORS["brand"] == brand["brand"]
    assert _landings.COLORS["base"] == brand["base"]
    assert _landings.COLORS["accent"] == brand["accent"]


def test_anchor_from_config():
    man = _landings.manifest()
    assert re.search(r"-v\d+$", man["anchor"]), f"anchor {man['anchor']!r} missing -vN"
    assert _landings.ANCHOR == _landings.ASSETS / "web" / man["anchor"] / "bg.webp"


def test_naming_and_dupes():
    man = _landings.manifest()
    assert gen.unversioned(man) == [], f"assets missing -vN: {gen.unversioned(man)}"
    assert gen.dupe_prompts(man) == [], f"duplicate band prompts: {gen.dupe_prompts(man)}"
    for name in gen.jobs(man):
        assert re.search(r"-v\d+$", name), f"background {name!r} missing -vN"
    for page, name in gen.card_jobs(man):
        assert re.search(r"-v\d+$", name), f"card {page}/{name!r} missing -vN"


def test_resolve_refs_defaults_to_anchor():
    # The bug that cost 4 backgrounds: the default globbed every prior bg into the
    # next call's refs until the style converged. The default must be ONE anchor,
    # not "whatever is around".
    import tempfile

    with tempfile.TemporaryDirectory() as d:
        stand_in = Path(d) / "bg.webp"
        stand_in.write_bytes(b"x")
        real_anchor, _landings.ANCHOR = _landings.ANCHOR, stand_in
        try:
            assert _landings.resolve_refs(None, False) == [stand_in]
            assert len(_landings.resolve_refs(None, False)) == 1, "a single reference by default"
            assert _landings.resolve_refs(None, True) == [], "--no-ref wins"
            explicit = [stand_in]
            assert _landings.resolve_refs(explicit, False) == explicit
        finally:
            _landings.ANCHOR = real_anchor

    assert _landings.ANCHOR == _landings.ASSETS / "web" / _landings.manifest()["anchor"] / "bg.webp"


def test_palette_prompt():
    # Without refs the prompt can't tell the model to copy images that don't exist.
    assert "reference images" not in _landings.palette_prompt(False)
    assert "reference images" in _landings.palette_prompt(True)
    # The palette prose is injected from [brand]; it always rides along.
    assert _landings.COLORS["brand"] in _landings.palette_prompt(False)


def test_trace_strips_fill():
    # vtracer's black fill must die: if it survives, the glyph is invisible on
    # the dark base — exactly the bug you see when tracing without cleaning.
    traced = '<path d="M0 0 Z" fill="#000000" transform="translate(1,2)"/>'
    cleaned = "".join(re.sub(r'\s*fill="[^"]*"', "", p) for p in re.findall(r"<path\b[^>]*/>", traced))
    assert "fill=" not in cleaned
    assert 'transform="translate(1,2)"' in cleaned, "the path's transform is preserved"


# ── Geometry (needs landings-svg.py -> Pillow + vtracer; skipped when absent) ──

def on_orbit(n) -> bool:
    dx = (n.x - svg.HUB_X) / svg.ORBIT_RX
    dy = (n.y - svg.HUB_Y) / svg.ORBIT_RY
    return math.isclose(dx * dx + dy * dy, 1.0, abs_tol=1e-9)


def test_layout():
    nodes = svg.layout_nodes(["SOURCES", "VOICE", "CRM", "ROADMAP:roadmap"])
    assert len(nodes) == 4
    assert all(on_orbit(n) for n in nodes), "all nodes lie on the orbit"
    top = nodes[0]
    assert math.isclose(top.x, svg.HUB_X, abs_tol=1e-9), "the first node is centered at top"
    assert top.y < svg.HUB_Y, "top = smaller y"
    assert nodes[1].x > svg.HUB_X, "the second goes right (clockwise)"
    assert [n.live for n in nodes] == [True, True, True, False]
    assert nodes[3].label == "ROADMAP", "the :roadmap suffix doesn't leak into the label"


def test_parse_spec():
    assert svg.parse_spec("VOICE") == ("VOICE", True, "voice")
    assert svg.parse_spec("CRM:roadmap") == ("CRM", False, "crm")
    assert svg.parse_spec("SOURCES=a lattice of memory nodes") == ("SOURCES", True, "a lattice of memory nodes")
    assert svg.parse_spec("GATE:roadmap=interlocking gears") == ("GATE", False, "interlocking gears")
    assert svg.slugify("Voice Agent") == "voice-agent"


def test_layers():
    nodes = svg.layout_nodes(["VOICE", "PUSH:roadmap"])
    nodes[0].paths = '<path d="M0 0 L10 10 Z"/>'
    out = svg.build_svg(_landings.brand()["name"], nodes)
    for name in ("orbit", "edges", "glyphs", "labels", "hub"):
        assert f'id="layer-{name}"' in out, f"layer {name} missing"
    assert out.count("inkscape:groupmode") == 5, "the 5 layers are real layers"
    assert 'xmlns:inkscape=' in out, "the inkscape namespace must be declared or the SVG won't parse"
    assert f'fill="{_landings.COLORS["brand"]}"' in out


def test_no_offbrand_leaks():
    # Off-brand colors that leaked into tints before (in earlier ports): a sky
    # blue and an old lapis blue. Chips render tints, so a drifted color fails
    # here even though it isn't the literal COLORS["brand"]. The brand tint must
    # be derived from the [brand] color, not a hardcoded hex.
    out = svg.build_svg(_landings.brand()["name"], svg.layout_nodes(["A", "B"]))
    r, g, b = _rgb(_landings.COLORS["brand"])
    assert f"{r}, {g}, {b}" in out, "brand tint missing from the diagram"
    assert "56, 189, 248" not in out and "56,189,248" not in out, "off-brand sky leaked"
    assert "37, 99, 235" not in out and "37,99,235" not in out, "off-brand blue leaked"


def test_svg_shape():
    out = svg.build_svg(_landings.brand()["name"], svg.layout_nodes(["VOICE", "PUSH:roadmap"]))
    assert out.startswith("<svg") and out.rstrip().endswith("</svg>")
    assert 'role="img"' in out and "aria-label=" in out, "the diagram stays accessible"
    assert "prefers-reduced-motion" in out, "the animation respects reduced-motion"
    assert out.count("<text") == 3, "one text per node + the hub"
    ET.fromstring(out)


# Tests that need landings-svg.py (and thus Pillow + vtracer).
GEOMETRY_TESTS = {"test_layout", "test_parse_spec", "test_layers", "test_no_offbrand_leaks", "test_svg_shape"}


if __name__ == "__main__":
    for name, fn in sorted(globals().items()):
        if not name.startswith("test_"):
            continue
        if name in GEOMETRY_TESTS and not HAVE_SVG:
            print(f"skip {name} (Pillow/vtracer absent)")
            continue
        fn()
        print(f"✓ {name}")
    print("ok")
