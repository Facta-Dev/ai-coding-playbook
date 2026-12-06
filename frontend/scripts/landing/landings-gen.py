#!/usr/bin/env python3
"""Declarative runner for scripts/landing/landings.toml.

Reads the manifest, skips what exists, pins --ref to the anchor, shells out to
landings-bg.py. It touches no pixels, writes no JSX, versions nothing.

Usage:
  python3 scripts/landings-gen.py --dry-run   # the plan, no API calls
  python3 scripts/landings-gen.py             # generate what's missing

It shells out rather than imports because the printed command is exactly what a
human can paste to redo one asset by hand.

To regenerate, bump the version in the manifest or delete the file by hand.
There is no --force: overwriting in place is the 30-day cache trap.
"""

from __future__ import annotations

import json
import re
import subprocess
import sys
import tomllib
from pathlib import Path

from _landings import ASSETS, REPO

# The manifest and sibling scripts live here (scripts/), not under REPO
# (which points at the frontend).
HERE = Path(__file__).resolve().parent
MANIFEST = HERE / "landings.toml"
BG = HERE / "landings-bg.py"
IMAGES = HERE / "landings-images.py"


def bg_path(name: str) -> Path:
    return ASSETS / "web" / name / "bg.webp"


def jobs(man: dict) -> dict[str, str]:
    """Backgrounds (heroes + bands). Bands are per-page, so the name carries the
    page prefix: caio-problem-v1."""
    out: dict[str, str] = {}
    for cfg in man["pages"].values():
        # Optional hero: home and the case studies predate this manifest and their
        # prompts are lost. Without this, a page can't be declared for its cards
        # alone without inventing a hero_prompt that generated nothing — i.e. lying.
        if cfg.get("hero") and cfg.get("hero_prompt"):
            out[cfg["hero"]] = cfg["hero_prompt"]
        # Only generate bands for GENERATED pages (those with hero_prompt).
        # Copy-only pages store NAMES as band values, not prompts — generating
        # them would produce garbage. Their backgrounds are copied by hand.
        if not cfg.get("hero_prompt"):
            continue
        for band, prompt in cfg.get("bands", {}).items():
            # The `-v1` was HARDCODED here while the docstring above described
            # "bump the version in the manifest" — a workflow the code did not
            # support. `why-v2` produced `about-why-v2-v1`. The key now carries its
            # own version when it has one, defaulting to -v1 as before.
            suffix = band if re.search(r"-v\d+$", band) else f"{band}-v1"
            out[f'{cfg["prefix"]}-{suffix}'] = prompt
    return out


def card_jobs(man: dict) -> dict[tuple[str, str], str]:
    """(page, name) -> prompt. No dedup, unlike bands: key-art renders at 100% —
    a repeat reads as a bug."""
    return {
        (page, name): prompt
        for page, cfg in man["pages"].items()
        for name, prompt in cfg.get("cards", {}).items()
    }


def card_path(page: str, name: str) -> Path:
    return ASSETS / "images" / page / f"im-{name}.webp"


def unversioned(man: dict) -> list:
    """Without -vN there is no way to regenerate without overwriting: expires 30d, no hash."""
    import re
    bad = [n for n in jobs(man) if not re.search(r"-v\d+$", n)]
    bad += [f"{p}/{n}" for p, n in card_jobs(man) if not re.search(r"-v\d+$", n)]
    return bad


def dupe_prompts(man: dict) -> list:
    """Two bands with the SAME prompt yield near-identical images; adjacent, they erase
    the band boundary. With per-page bands the risk is a copy-pasted prompt."""
    seen, dupes = {}, []
    for page, cfg in man["pages"].items():
        for band, prompt in cfg.get("bands", {}).items():
            key = prompt.strip().lower()
            if key in seen:
                dupes.append(f"{page}.{band} == {seen[key]}")
            seen[key] = f"{page}.{band}"
    return dupes


def write_manifest() -> None:
    """Write public/assets/landings/manifest.json: key -> {webp, avif, width,
    height, alt} for every generated background and card on disk. The app reads
    this to wire <picture>/<img> without hand-written paths. Skips silently (with
    a warning) if Pillow is absent — generation needs Pillow anyway, but the
    manifest must not block a --dry-run or a config-only invocation."""
    try:
        from PIL import Image
    except ImportError:
        print("landings-gen: Pillow not installed; skipping manifest.json", file=sys.stderr)
        return

    entries: dict[str, dict] = {}
    for bg in sorted(ASSETS.glob("web/*/bg.webp")):
        key = bg.parent.name
        with Image.open(bg) as im:
            w, h = im.size
        avif = bg.with_suffix(".avif")
        entries[key] = {
            "webp": str(bg.relative_to(ASSETS)),
            "avif": str(avif.relative_to(ASSETS)) if avif.exists() else "",
            "width": w,
            "height": h,
            "alt": "",  # full-bleed backgrounds are decorative (alt="", aria-hidden)
        }
    for img in sorted(ASSETS.glob("images/*/im-*.webp")):
        page, stem = img.parent.name, img.stem  # "im-<name>" -> name
        key = f"{page}/{stem}"
        with Image.open(img) as im:
            w, h = im.size
        avif = img.with_suffix(".avif")
        entries[key] = {
            "webp": str(img.relative_to(ASSETS)),
            "avif": str(avif.relative_to(ASSETS)) if avif.exists() else "",
            "width": w,
            "height": h,
            "alt": stem[3:].replace("-", " "),  # key-art is content: alt describes the subject
        }
    out = ASSETS / "manifest.json"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps({"assets": entries}, indent=2) + "\n")
    print(f"✓ {out.relative_to(REPO)} ({len(entries)} assets)")



def main() -> None:
    dry = "--dry-run" in sys.argv
    man = tomllib.loads(MANIFEST.read_text())

    # Validate the manifest BEFORE spending a single API call.
    if bad := unversioned(man):
        sys.exit(f"landings-gen: asset missing -vN suffix: {bad}")
    if dupes := dupe_prompts(man):
        sys.exit(f"landings-gen: duplicate band prompts: {dupes}")

    anchor = bg_path(man["anchor"])
    if not anchor.exists():
        sys.exit(f"landings-gen: anchor not found: {anchor}")

    plan = jobs(man)
    # The filesystem IS the cache: the version is in the name, so "exists" is
    # always the right answer — no separate state needed.
    todo = {n: p for n, p in plan.items() if not bg_path(n).exists()}
    print(f"{len(plan)} assets | {len(plan) - len(todo)} exist | {len(todo)} to generate")

    for name, prompt in todo.items():
        cmd = [
            sys.executable, str(BG), prompt,
            "--name", name,
            "--target", "web",  # explicit: landings-bg.py's default is `both` = 2x quota
            "--ref", str(anchor),
        ]
        print(f"  → {name}")
        if not dry:
            subprocess.run(cmd, check=True)

    # ── key-art ──
    cards = card_jobs(man)
    card_todo = {k: v for k, v in cards.items() if not card_path(*k).exists()}
    print(f"{len(cards)} key-art | {len(cards) - len(card_todo)} exist | {len(card_todo)} to generate")
    for (page, name), prompt in card_todo.items():
        cmd = [
            sys.executable, str(IMAGES), prompt,
            "--page", page,
            "--name", name,
            "--ref", str(anchor),  # pin ALWAYS: without this the style averages out
        ]
        # Per-card ratio override (e.g. a wide strip, 10:4). Without --aspect the
        # script falls back to 3:2.
        aspect = man["pages"][page].get("card_aspect", {}).get(name)
        if aspect:
            cmd += ["--aspect", aspect]
        print(f"  → {page}/im-{name}.webp{f'  ({aspect})' if aspect else ''}")
        if not dry:
            subprocess.run(cmd, check=True)

    if dry and (todo or card_todo):
        print("\n(--dry-run: no API calls made)")
    elif not dry:
        write_manifest()


if __name__ == "__main__":
    main()