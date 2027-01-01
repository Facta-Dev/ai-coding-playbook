#!/usr/bin/env python3
"""Set up Codex graph tools, or create/refresh the indexes in a project."""

import argparse
import json
import os
from pathlib import Path
import shlex
import shutil
import subprocess
import sys
import tempfile

SHARED = Path(__file__).resolve().parents[1] / "claude-kit/install-ai-tools.sh"
TOOLS = {"codegraph": "codegraph", "graphify": "graphify", "rtk": "rtk",
         "codebase-memory": "codebase-memory-mcp", "ocr": "ocr"}


def run(args):
    def execute(command, cwd=None):
        print("+", shlex.join(map(str, command)), flush=True)
        if not (args.check or args.dry_run):
            subprocess.run(command, check=True, cwd=cwd)

    if args.index:
        root = args.index.resolve(strict=True)
        if not root.is_dir() or root in (Path.home(), Path(root.anchor)):
            raise ValueError(f"Expected a project directory: {root}")
        code = root / ".codegraph/codegraph.db"
        graph = root / "graphify-out/graph.json"
        if args.check:
            if not (code.is_file() and graph.is_file()):
                raise ValueError(f"Missing indexes in {root}")
            return subprocess.call(["codegraph", "status", str(root), "--strict"])
        execute(["codegraph", "sync", root] if code.is_file() else
                ["codegraph", "init", "--yes", "--local-only", root], root)
        execute(["graphify", "update", "."], root)
        if not args.dry_run and not (code.is_file() and graph.is_file()):
            raise ValueError("One or more indexes were not created.")
        return 0

    missing = [name for name, command in TOOLS.items() if not shutil.which(command)]
    if missing:
        execute(["bash", SHARED, "--binaries-only", "--only=" + ",".join(missing)])
    errors = []
    if not args.dry_run:
        for tool in (*TOOLS.values(), "codex"):
            if not shutil.which(tool):
                errors.append(f"{tool} missing on PATH")
            elif tool != "ocr" and subprocess.run(
                    [tool, "--version"], capture_output=True, timeout=15).returncode:
                errors.append(f"{tool} failed its version probe")
    if errors and not args.check:
        raise ValueError(", ".join(errors))

    home = Path.home()
    codex = Path(os.environ.get("CODEX_HOME", home / ".codex"))
    if not any((root / "skills/graphify/SKILL.md").is_file() for root in (home / ".agents", codex)):
        if args.check:
            errors.append("Graphify skill is absent")
        elif codex != home / ".codex":
            errors.append("Graphify's installer requires the default CODEX_HOME. Use $recon here.")
        else:
            # Some Graphify versions also write to the cwd. Never change the operator's project.
            with tempfile.TemporaryDirectory() as tmp:
                execute(["graphify", "install", "--platform", "codex"], tmp)

    servers = {} if args.dry_run or not shutil.which("codex") else {
        item["name"]: item for item in json.loads(subprocess.check_output(
            ["codex", "mcp", "list", "--json"], text=True, timeout=30))}
    for name, extra, cmd in [
        ("codegraph", [], ["codegraph", "serve", "--mcp"]),
        ("codebase-memory-mcp", ["--env", "CBM_STARTUP_TIMEOUT_MS=90000"], ["codebase-memory-mcp"]),
    ]:
        if name in servers:
            if not servers[name]["enabled"]:
                errors.append(f"{name} disabled (preserved)")
            continue
        if args.check:
            errors.append(f"{name} MCP missing")
        else:
            execute(["codex", "mcp", "add", name, *extra, "--", *cmd])
    if errors:
        raise ValueError(", ".join(errors))
    print("Codex graph tools: " + ("preview" if args.dry_run else "OK"))
    return 0


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--index", type=Path, help="only create or refresh indexes in this project")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--dry-run", action="store_true", help="preview without writing")
    mode.add_argument("--check", action="store_true", help="check the toolchain or the specified indexes")
    try:
        sys.exit(run(parser.parse_args()))
    except (OSError, KeyError, ValueError, subprocess.SubprocessError) as error:
        sys.exit(f"Codex graph tools: {error}")
