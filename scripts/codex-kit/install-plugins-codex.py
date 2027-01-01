#!/usr/bin/env python3
"""Reconcile the shared plugin inventory using Codex's own marketplace client."""

import argparse
import json
import os
from pathlib import Path
import shlex
import subprocess
import sys

SHARED = Path(__file__).resolve().parents[1] / "claude-kit"


def packs(script):
    # Keep the marketplace IDs, multi-plugin packs and repo aliases in one place.
    source = (SHARED / script).read_text()
    block = source.split("\nPACKS=(\n", 1)[1].split("\n)", 1)[0]
    for row in shlex.split(block, comments=True):
        yield row.split("|")


def catalog():
    for plugin, market, source in packs("install-plugins.sh"):
        yield "base", market, source, [plugin]
    yield "base", "understand-anything", "Egonex-AI/Understand-Anything", [
        "understand-anything@understand-anything"]
    org = os.environ.get("FACTA_ORG", "Facta-Dev")
    for repo, market, plugins in packs("install-skill-packs.sh"):
        group = "beautiful" if market.startswith("beautiful-") else "packs"
        yield group, market, f"{org}/{repo}", [f"{p}@{market}" for p in plugins.split(",")]


def listing(*args):
    data = subprocess.check_output(["codex", "plugin", *args, "--json"], text=True, timeout=120)
    return json.loads(data)


def inventory(market):
    # A named marketplace uses its local index, even when the remote catalog is offline.
    data = listing("list", "--marketplace", market)
    return {item["pluginId"]: item["enabled"] for item in data["installed"]}


def run(args):
    rows = list(catalog())
    names = {entry for group, market, _, _ in rows for entry in (group, market)}
    only = set(args.only.split(",")) if args.only else names
    if only - names:
        raise ValueError(f"Unknown plugin group or marketplace: {sorted(only - names)}")
    if args.dry_run:
        # A preview works offline, even before Codex itself has been installed.
        markets = set()
    else:
        markets = {item["name"] for item in listing("marketplace", "list")["marketplaces"]}
    errors = []
    selected = set()

    def execute(*parts):
        cmd = ["codex", "plugin", *parts]
        if args.dry_run:
            print("+", shlex.join(cmd))
            return True
        result = subprocess.run(cmd, timeout=300)
        if result.returncode:
            errors.append(shlex.join(cmd))
        return result.returncode == 0

    for group, market, source, ids in rows:
        if group not in only and market not in only:
            continue
        selected.update(ids)
        installed = inventory(market) if market in markets else {}
        added = []
        for plugin in ids:
            if plugin in installed:
                if not installed[plugin]:
                    errors.append(f"disabled (preserved): {plugin}")
                continue
            if args.check:
                errors.append(f"missing: {plugin}")
                continue
            if market not in markets:
                if args.local and group != "base":
                    path = args.directory / source.split("/")[-1]
                    if not args.dry_run and not path.is_dir():
                        errors.append(f"missing checkout: {path}")
                        break
                    source = str(path.resolve())
                if not execute("marketplace", "add", source):
                    break
                markets.add(market)
            if execute("add", plugin):
                added.append(plugin)
        if added and not args.dry_run:
            active = inventory(market)
            errors.extend(f"inactive: {key}" for key in added if not active.get(key))
    for error in errors:
        print(error, file=sys.stderr)
    print(f"Selected {len(selected)} plugins, {len(errors)} issues.")
    return int(bool(errors))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--only", help="comma-separated base, beautiful, packs or exact marketplace names")
    parser.add_argument("--local", action="store_true", help="use local working-set clones for skill packs")
    parser.add_argument("--dir", type=Path, dest="directory", default=Path.home() / "work")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--check", action="store_true", help="report missing and disabled plugins")
    mode.add_argument("--dry-run", action="store_true", help="print the full clean-install plan offline")
    try:
        return run(parser.parse_args())
    except (OSError, ValueError, KeyError, subprocess.SubprocessError) as error:
        sys.exit(f"Plugin inventory failed: {error}")


if __name__ == "__main__":
    sys.exit(main())
