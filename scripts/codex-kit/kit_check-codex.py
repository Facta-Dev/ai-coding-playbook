#!/usr/bin/env python3
"""Check the installed shared Codex workflow without a checkout or network access."""

import argparse
import json
import os
from pathlib import Path
import re
import sys
import tempfile
import tomllib

AGENTS = ("advisor", "blueprint-validator", "code-scout", "kit-curator",
          "playbook-curator", "playbook-reviewer", "stack-researcher")
SKILLS = ("blueprint", "kit-audit", "recon", "retro", "spec-clarify",
          "spec-new", "spec-plan", "spec-tasks", "spec-verify", "tdd-cycle")
ASSETS = ("spec-new/assets/spec-codex.md", "spec-plan/assets/plan-codex.md",
          "spec-tasks/assets/tasks-codex.md", "retro/assets/lessons-codex.md",
          "blueprint/assets/blueprint-codex.md", "blueprint/assets/tasks-codex.md",
          "blueprint/scripts/blueprint-lint-codex.py")


def check(project=None):
    root = project or Path.home()
    codex = root / ".codex" if project else Path(os.environ.get("CODEX_HOME", root / ".codex"))
    skills = root / ".agents/skills"
    errors = []
    required = [(root if project else codex) / "AGENTS.md"]
    required.extend(skills / item for item in ASSETS)
    required.extend(codex / "rules" / name for name in ("diagrams-codex.md", "memory-ops-codex.md"))
    for path in required:
        if not path.is_file():
            errors.append(f"Missing {path}")
    for name in SKILLS:
        path = skills / name / "SKILL.md"
        try:
            text = path.read_text()
            header = re.match(r"^---\nname: (.+)\ndescription: (.+)\n---\n", text)
            if not header or header[1] != name or not text[header.end():].strip():
                errors.append(f"Invalid skill {path}")
        except OSError as error:
            errors.append(f"{path}: {error.strerror}")
    for name in AGENTS:
        path = codex / "agents" / f"{name}-codex.toml"
        try:
            role = tomllib.loads(path.read_text())
            if (role.get("name") != name or not role.get("description")
                    or not role.get("developer_instructions") or "model" in role):
                errors.append(f"Invalid role or unexpected model pin in {path}")
            if path.with_name(f"{name}.toml").exists():
                errors.append(f"Check legacy role {name}.toml for a name collision")
        except (OSError, ValueError) as error:
            errors.append(f"{path}: {error}")
    return {"agents": len(AGENTS), "skills": len(SKILLS), "errors": errors}


def self_test() -> int:
    """A complete project kit validates clean; corrupt roles and missing assets are caught."""
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp) / "kit"
        codex = root / ".codex"
        skills = root / ".agents/skills"
        for name in SKILLS:
            path = skills / name / "SKILL.md"
            path.parent.mkdir(parents=True)
            path.write_text(f"---\nname: {name}\ndescription: self-test {name}\n---\n\nBody.\n")
        for name in AGENTS:
            path = codex / "agents" / f"{name}-codex.toml"
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(f'name = "{name}"\ndescription = "Self-test"\n'
                            'developer_instructions = "Work."\n')
        for asset in ASSETS:
            path = skills / asset
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text("# asset\n")
        (root / "AGENTS.md").write_text("# AGENTS\n")
        for name in ("diagrams-codex.md", "memory-ops-codex.md"):
            path = codex / "rules" / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text("# rule\n")
        clean = check(root)
        assert not clean["errors"], clean["errors"]
        assert clean["agents"] == len(AGENTS) and clean["skills"] == len(SKILLS), clean
        (codex / "agents" / f"{AGENTS[0]}-codex.toml").write_text(f'name = "{AGENTS[0]}"\n')
        (skills / ASSETS[0]).unlink()
        corrupt = check(root)
        assert len(corrupt["errors"]) == 2, corrupt["errors"]
        assert any("Invalid role" in line for line in corrupt["errors"]), corrupt["errors"]
        assert any("Missing" in line for line in corrupt["errors"]), corrupt["errors"]
    print("self-test: OK")
    return 0


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--project", type=Path, help="standalone project instead of the user installation")
    parser.add_argument("--json", action="store_true", help="print machine-readable findings")
    parser.add_argument("--self-test", action="store_true", help="run built-in parser checks")
    args = parser.parse_args()
    if args.self_test:
        sys.exit(self_test())
    report = check(args.project)
    if args.json:
        print(json.dumps(report))
    else:
        for error in report["errors"]:
            print(error, file=sys.stderr)
        print(f"Checked {report['agents']} roles and {report['skills']} skills, "
              f"{len(report['errors'])} issues.")
    sys.exit(int(bool(report["errors"])))
