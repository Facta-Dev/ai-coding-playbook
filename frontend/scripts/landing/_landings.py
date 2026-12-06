#!/usr/bin/env python3
"""Shared core for the landings-* scripts.

Holds the brand palette and prompt prose (read from `landings.toml` `[brand]`),
the output paths, and the Gemini image transport (auth + retry). Pixel handling
does NOT live here — each script does its own (jpg / webp / transparent png /
vector tracing) — so it stays in each one.

Brand is config, never code: every color and every prompt palette block comes
from the `[brand]` section of `landings.toml`, so a different product changes one
file instead of this module.

Auth chain (first match wins): Vertex (gcloud login or service account) ->
`$GEMINI_API_KEY` -> `~/.claude/settings.json` (env) -> `~/.config/nanobanana/key`.
"""

from __future__ import annotations

import base64
import json
import os
import sys
import time
import tomllib
import urllib.error
import urllib.request
from pathlib import Path

# Scripts live in scripts/landing/; assets are served by Vite from the SPA's
# public/ dir (copied verbatim into dist/), so no copy step.
REPO = Path(__file__).resolve().parents[2]
ASSETS = REPO / "public" / "assets" / "landings"
MANIFEST = Path(__file__).resolve().parent / "landings.toml"

API_BASE = "https://generativelanguage.googleapis.com/v1beta/models"
DEFAULT_MODEL = "gemini-3.1-flash-image"
SIZES = ["512px", "1K", "2K", "4K"]


def manifest() -> dict:
    """The whole landings.toml, parsed on demand."""
    return tomllib.loads(MANIFEST.read_text())


def brand() -> dict:
    """The [brand] block — the single source of truth for palette and prose."""
    return manifest()["brand"]


def colors() -> dict:
    """The COLORS map consumed by the scripts, built from the [brand] block."""
    b = brand()
    return {
        "base": b["base"],
        "dark": b["dark"],
        "panel": b["panel"],
        "elevated": b["elevated"],
        "brand": b["brand"],
        "brand_text": b["brand_text"],
        "brand_deep": b["brand_deep"],
        "accent": b["accent"],
        "muted": b["muted"],
        "white": b["white"],
        "light": b["light"],
        "warning": b["warning"],
    }


def rgba(hex_color: str, alpha: float) -> str:
    """'#14B8A6' -> 'rgba(20, 184, 166, 0.10)'. Used by the SVG diagram palette."""
    h = hex_color.lstrip("#")
    r, g, b = int(h[0:2], 16), int(h[2:4], 16), int(h[4:6], 16)
    return f"rgba({r}, {g}, {b}, {alpha:.2f})"


# Computed once at import: the scripts and the test read these as module-level
# constants. They are derived from landings.toml, never hardcoded here.
_BRAND = brand()
COLORS = colors()

# The style anchor: the ONLY default reference. The anchor hero is generated
# FIRST with --no-ref, so it inherits nothing — that's what makes it the anchor.
# Everything else pins here and inherits palette, light and texture from one source.
ANCHOR = ASSETS / "web" / manifest()["anchor"] / "bg.webp"

# ── Vertex AI as a fallback when the Gemini free tier is exhausted ────────────
# The free tier has a daily cap (~hundreds of images). Vertex is a paid GCP
# project with its own quota, so it unlocks a large batch. Enabled via
# LANDINGS_VERTEX_SA=<service-account json path> or a gcloud login; the key
# never touches the code or the repo. No project ids are baked in — set them via
# LANDINGS_VERTEX_PROJECTS (comma-separated) for the org that owns the quota.
VERTEX_SA_ENV = "LANDINGS_VERTEX_SA"
# Vertex uses the requested --model (= DEFAULT_MODEL) unless explicitly overridden.
VERTEX_MODEL_OVERRIDE = os.environ.get("LANDINGS_VERTEX_MODEL", "").strip()
VERTEX_LOCATION = os.environ.get("LANDINGS_VERTEX_LOCATION", "global")
_VERTEX_TOKEN: dict = {}  # cache {token, project}


def _vertex_creds():
    """Load the SA and return (token, project), cached and refreshed."""
    from google.oauth2 import service_account
    from google.auth.transport.requests import Request
    sa_path = os.environ[VERTEX_SA_ENV]
    creds = _VERTEX_TOKEN.get("creds")
    if creds is None:
        creds = service_account.Credentials.from_service_account_file(
            sa_path, scopes=["https://www.googleapis.com/auth/cloud-platform"])
        _VERTEX_TOKEN["creds"] = creds
        _VERTEX_TOKEN["project"] = json.loads(Path(sa_path).read_text())["project_id"]
    if not creds.valid:
        creds.refresh(Request())
    return creds.token, _VERTEX_TOKEN["project"]


# ── gcloud (user ADC) multi-project ───────────────────────────────────────────
# Vertex's rate cap is PER project+region. With an existing gcloud login
# (`gcloud auth login`), a user token can hit SEVERAL projects, so we rotate and
# a 429 on one falls through to the next instead of stalling the batch.
# Projects come from LANDINGS_VERTEX_PROJECTS (comma-separated) — no defaults.
_GCLOUD: dict = {}  # cache {token}


def vertex_projects() -> list[str]:
    env = os.environ.get("LANDINGS_VERTEX_PROJECTS", "").strip()
    return [p.strip() for p in env.split(",") if p.strip()]


def gcloud_token() -> str | None:
    """Bearer token from the existing gcloud user login (`gcloud auth print-access-token`).
    No `application-default login` needed: uses the login that's already done. None if
    gcloud is missing or there's no session."""
    import shutil
    import subprocess
    if "token" in _GCLOUD:
        return _GCLOUD["token"]
    if not shutil.which("gcloud"):
        _GCLOUD["token"] = None
        return None
    try:
        out = subprocess.run(
            ["gcloud", "auth", "print-access-token"],
            capture_output=True, text=True, timeout=30,
        )
        _GCLOUD["token"] = out.stdout.strip() or None
    except Exception:
        _GCLOUD["token"] = None
    return _GCLOUD["token"]


def _vertex_host() -> str:
    return ("aiplatform.googleapis.com" if VERTEX_LOCATION == "global"
            else f"{VERTEX_LOCATION}-aiplatform.googleapis.com")


def vertex_endpoints(model: str) -> list[tuple[str, dict[str, str]]]:
    """List of Vertex (url, headers) to try in order, rotating on 429. gcloud
    (multi-project) first; the SA (single project) last as a fallback."""
    vmodel = VERTEX_MODEL_OVERRIDE or model
    host = _vertex_host()
    eps: list[tuple[str, dict[str, str]]] = []
    if tok := gcloud_token():
        h = {"Authorization": f"Bearer {tok}"}
        for proj in vertex_projects():
            eps.append((f"https://{host}/v1/projects/{proj}/locations/{VERTEX_LOCATION}"
                        f"/publishers/google/models/{vmodel}:generateContent", h))
    if os.environ.get(VERTEX_SA_ENV, "").strip():
        tok, proj = _vertex_creds()
        eps.append((f"https://{host}/v1/projects/{proj}/locations/{VERTEX_LOCATION}"
                    f"/publishers/google/models/{vmodel}:generateContent",
                    {"Authorization": f"Bearer {tok}"}))
    return eps


# Palette prose lives in landings.toml [brand] — it describes the scene; the hex
# ramp is injected from config, never from the model. These constants are read
# once and shared by every script that builds an image prompt.
_PALETTE = _BRAND["palette"].strip()
_PALETTE_BG = _BRAND["palette_bg"].strip()
_MATCH_REFS = "Match the color palette, lighting mood, and painterly texture of the reference images — "
# States the positive first (primary-dominant), then bans the off-brand drift,
# and demotes the accent to a small glint.
EXCLUDE_WARM = _BRAND["exclude_warm"].strip()


def palette_prompt(has_refs: bool, restrained: bool = False) -> str:
    """Palette block. `restrained=True` for backgrounds (calm, no gem objects); default =
    key-art (primary light-object + accent glints). Only points at the references when
    some are actually sent — on the first run there is no background to copy the style from."""
    palette = _PALETTE_BG if restrained else _PALETTE
    return (_MATCH_REFS if has_refs else "") + palette


def _prog() -> str:
    """Calling script's name, for error prefixes."""
    return Path(sys.argv[0]).stem


def find_api_key() -> str:
    # Vertex (gcloud multi-project or SA) wins over the Dev API — separate quota from
    # the (capped) free tier; gcloud reuses the existing user login.
    if gcloud_token() or os.environ.get(VERTEX_SA_ENV, "").strip():
        return "__VERTEX__"
    if key := os.environ.get("GEMINI_API_KEY", "").strip():
        return key
    settings = Path.home() / ".claude/settings.json"
    if settings.exists():
        key = json.loads(settings.read_text()).get("env", {}).get("GEMINI_API_KEY", "")
        if key:
            return key
    key_file = Path.home() / ".config/nanobanana/key"
    if key_file.exists() and (key := key_file.read_text().strip()):
        return key
    sys.exit(f"{_prog()}: GEMINI_API_KEY not found")


def image_part(path: Path) -> dict:
    mime = {".png": "image/png", ".webp": "image/webp"}.get(path.suffix.lower(), "image/jpeg")
    return {"inlineData": {"mimeType": mime, "data": base64.b64encode(path.read_bytes()).decode()}}


def resolve_refs(explicit: list[Path] | None, no_ref: bool) -> list[Path]:
    """Style references: the explicit ones, or the anchor.

    This used to glob web/*/bg*.jpg and self-poison: every new bg joined the next
    call's references, so calls dragged a growing pile and the style averaged out.
    One fixed anchor is what makes the set cohere instead of converge.
    """
    if no_ref:
        return []
    paths = explicit or [ANCHOR]
    for p in paths:
        if not p.exists():
            sys.exit(f"{_prog()}: reference not found: {p}")
    return paths


def _post(url: str, auth: dict[str, str], body_bytes: bytes) -> tuple[dict | None, int | None, str]:
    """One POST. Returns (payload, http_code|None, detail); payload=None on error."""
    req = urllib.request.Request(url, data=body_bytes, headers={"Content-Type": "application/json", **auth})
    try:
        with urllib.request.urlopen(req, timeout=180) as res:
            return json.load(res), None, ""
    except urllib.error.HTTPError as e:
        return None, e.code, e.read().decode(errors="replace")[:300]
    except urllib.error.URLError as e:
        return None, None, str(e.reason)


def _extract_image(payload: dict) -> bytes:
    candidate = (payload.get("candidates") or [{}])[0]
    for part in candidate.get("content", {}).get("parts", []):
        inline = part.get("inlineData") or part.get("inline_data") or {}
        if data := inline.get("data"):
            return base64.b64decode(data)
    reason = payload.get("promptFeedback", {}).get("blockReason") or candidate.get(
        "finishReason", "no image in response"
    )
    raise RuntimeError(reason)


def generate(key: str, model: str, prompt: str, refs: list[dict], aspect: str, size: str) -> bytes:
    body_bytes = json.dumps({
        # role:"user" is required by Vertex, accepted by the Dev API — sent always.
        "contents": [{"role": "user", "parts": [*refs, {"text": prompt}]}],
        "generationConfig": {
            "responseModalities": ["IMAGE"],
            "imageConfig": {"aspectRatio": aspect, "imageSize": size},
        },
    }).encode()

    # Vertex (gcloud multi-project and/or SA): rotate endpoints; a 429 on one
    # project falls to the next (a separate quota bucket) instead of stalling. 2 rounds.
    if key == "__VERTEX__":
        eps = vertex_endpoints(model)
        if not eps:
            sys.exit(f"{_prog()}: no Vertex creds (gcloud or SA)")
        last = ""
        for _ in range(2):
            for url, auth in eps:
                payload, code, detail = _post(url, auth, body_bytes)
                if payload is not None:
                    try:
                        return _extract_image(payload)
                    except RuntimeError as e:
                        sys.exit(f"{_prog()}: model returned no image ({e})")
                last = f"HTTP {code}: {detail}" if code else f"network: {detail}"
                # 403 rotates too: a permission denial is project-scoped.
                if code in (403, 429, 500, 503) or code is None:
                    proj = url.split("/projects/")[1].split("/")[0]
                    print(f"  {code or 'net'} on {proj}, rotating project", file=sys.stderr)
                    time.sleep(4)
                    continue
                sys.exit(f"{_prog()}: API error {last}")
            time.sleep(10)  # between rounds, let the per-minute quota refill
        sys.exit(f"{_prog()}: Vertex exhausted after rotating projects ({last})")

    # Dev API (x-goog-api-key): single endpoint, backoff.
    url = f"{API_BASE}/{model}:generateContent"
    for attempt in range(3):
        payload, code, detail = _post(url, {"x-goog-api-key": key}, body_bytes)
        if payload is not None:
            try:
                return _extract_image(payload)
            except RuntimeError as e:
                sys.exit(f"{_prog()}: model returned no image ({e})")
        if code in (429, 500, 503) and attempt < 2:
            wait = 10 * (attempt + 1)
            print(f"  HTTP {code}, retrying in {wait}s", file=sys.stderr)
            time.sleep(wait)
            continue
        sys.exit(f"{_prog()}: API error {code}: {detail}" if code else f"{_prog()}: network error: {detail}")


def variant_path(base: Path, stem: str, ext: str, i: int, n: int) -> Path:
    suffix = f"-{i + 1}" if n > 1 else ""
    return base / f"{stem}{suffix}.{ext}"


def report(out: Path) -> None:
    print(f"✓ {out.relative_to(REPO)} ({out.stat().st_size / 1024:.0f} KB)")
