#!/usr/bin/env python3
"""Build Codex editions from the shared catalog and validate native guides and links."""

import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUTPUT = ROOT / "codex/playbooks"
# The CLI lifecycle, installation and review procedures have their own native text.
AUTHORED = {"INSTALL", "MASTER_PART2", "CLAUDE_CODE", "CLAUDE_CODE_PART2",
            "CLAUDE_CODE_PART3", "REA", "REA_PART2"}
FILE = re.compile(r"\b(PLAYBOOK_[A-Z0-9_]+)\.md\b")
LINK = re.compile(r"\]\(([^()\s]+\.md)(?:#[^)]*)?\)")


def section(text, start, end, replacement):
    left = text.index(start)
    right = text.index(end, left)
    return text[:left] + replacement.strip("\n") + "\n\n" + text[right:]


def blueprint(text):
    text = section(text, "### 4.1 The Facta tooling map", "## 5. The fail list", """
### 4.1 Codex tooling

Use `$blueprint` and its bundled `assets/blueprint-codex.md` and
`assets/tasks-codex.md`. Ask `stack-researcher` to verify package identity
and versions, then ask `blueprint-validator` for an independent audit. Use
`$recon` to map existing systems. For missing helpers, state the fallback and
perform the same checks inline. Record source links and dates alongside pins.

### 4.2 Model selection

Start the design with `codex-ollama` or `codex-openai`. The roles inherit
the selected model. Keep escalation manual and use the approved provider
for the project's data classification.
""")
    text = section(text, "    ├── CLAUDE.md", "## 7. The step contract", """
    ├── AGENTS.md
    ├── <verify-critical config>
    ├── .agents/skills/<name>/SKILL.md
    └── .codex/agents/<role>-codex.toml
```

Merge project instructions with existing `AGENTS.md` content. Include every
fixture and configuration needed by Verify. Emit only the project skills and
roles needed by the design. Record access requirements for operator review.
A single-file design embeds §19 as fenced blocks and resumes manually. In a
bundle, run `python3 scripts/blueprint-lint-codex.py --codex <bundle>` from
the installed blueprint skill directory before handing off to the builder.
""")
    for old, new in (
        ("scripts/claude-kit/blueprint-lint.py", "scripts/blueprint-lint-codex.py --codex"),
        ("kit/skills/blueprint/SKILL.md", ".agents/skills/blueprint/SKILL.md"),
        ("kit/agents/blueprint-validator.md", ".codex/agents/blueprint-validator-codex.toml"),
        ("kit/agents/stack-researcher.md", ".codex/agents/stack-researcher-codex.toml"),
        ("kit/templates/blueprint/tasks.md", ".agents/skills/blueprint/assets/tasks-codex.md"),
        ("kit/templates/blueprint/*.md", ".agents/skills/blueprint/assets/*-codex.md"),
        ("workspace/.claude/commands/", "workspace/.codex/commands/"),
    ):
        text = text.replace(old, new)
    return text


def adapt(pid, text):
    if pid == "MASTER":
        text = section(text, "> Verification note", "## 1. The playbook set", """
> This is the Codex edition. Consult [the verification register](../../verify-register-codex.md)
> for CLI compatibility. Each shared ID resolves to its Codex edition in
> [the manifest](../../manifest-codex.json).
""")
        text = text.replace("tells Claude", "tells Codex")
    if pid == "MASTER_PART3":
        text = re.sub(r"(?m)^\| Claude Code \| Docs baseline .*",
                      "| Codex CLI | Recheck provider selection and discovery with "
                      "`python3 scripts/codex-kit/verify-codex.py` after an upgrade | CLAUDE_CODE, MASTER |", text)
        text = text.replace("`claude`", "`codex`").replace("Claude session", "Codex session")
        text = text.replace("human → Claude", "human → Codex").replace("`/context`", "`/status`")
        text = text.replace("`doctor`, `/doctor` prompt checks", "`$kit-audit`, `/hooks`")
    if pid == "BLUEPRINT":
        text = blueprint(text)
    if pid == "MCP_CODE_MODE_RUST_PART2":
        text = section(text, "* **Consuming the gateway", "* **Kit alignment", """
* **Connect a reviewed server** with `codex mcp add NAME --url URL`. Inspect
  the connection in `/mcp`. Use approved authentication and restrict the
  server's capabilities to the necessary operations.
* **Execution boundaries** belong to the server and client. Verify the
  gateway's audit trail, isolation and permission checks independently.
""")
        text = text.replace('allowed_clients = ["claude-code"]', 'allowed_clients = ["codex"]')
    if pid == "MOBILE_IOS_SWIFT":
        text = re.sub(r"(?m)^\* \*\*Claude Code loop:.*$",
                      "* **Codex CLI loop** — run the documented Xcode build and test commands "
                      "from the project root. Capture the selected simulator and report failed tests.", text)
    lines = []
    for line in text.splitlines():
        # Product examples, comparative claims and vendor attributions retain their identity.
        if not (line.startswith("| CLI ecosystem") or "Claude Code itself ships" in line
                or pid.startswith("CLI") and "with Claude Code" not in line):
            line = line.replace("Claude Code", "Codex CLI")
        line = line.replace("to Claude;", "to Codex;").replace("Claude generates", "Codex generates")
        line = line.replace("Claude composes", "Codex composes")
        lines.append(line)
    text = "\n".join(lines) + "\n"
    for source, target in (
        ("CLAUDE.md", "AGENTS.md"), (".claude/rules/playbooks.md", ".codex/rules/playbooks-codex.md"),
        ("`manifest.json`", "`manifest-codex.json`"), ("`verify-register.md`", "`verify-register-codex.md`"),
        ("`.claude/`", "`.codex/`, `.agents/skills/`"),
        (".claude/            # agents, skills, commands, schemas, settings",
         ".codex/             # agents and rule references\n  .agents/skills/     # project workflows"),
        ("(NEW_UPDATE_PLAYBOOK.md)", "(../../NEW_UPDATE_PLAYBOOK-codex.md)"),
        ("`NEW_UPDATE_PLAYBOOK.md`", "`NEW_UPDATE_PLAYBOOK-codex.md`"),
        ("(CLAUDE_CODE_ROUTING_MODELS_OLLAMA.md)", "(../../CLAUDE_CODE_ROUTING_MODELS_OLLAMA-codex.md)"),
        ("`CLAUDE_CODE_ROUTING_MODELS_OLLAMA.md`", "`CLAUDE_CODE_ROUTING_MODELS_OLLAMA-codex.md`"),
    ):
        text = text.replace(source, target)
    return FILE.sub(r"\1-codex.md", text)


def edition(entry, source):
    original = (ROOT / source).read_text()
    text = adapt(entry["id"], original)
    header, body = text.split("\n---\n", 1)
    intro = body.lstrip().split("\n", 1)
    if not intro[0].startswith("# "):
        raise ValueError(f"No title in {source}")
    routing = entry["appliesTo"]
    scope = ", ".join(f"`{path}`" for path in routing.get("paths", [])[:4])
    if not scope:
        scope = ", ".join(routing.get("keywords", [])) or entry["id"]
    guide = (f"<!-- Generated from {source} by generate-playbooks-codex.py. -->\n\n"
             f"> **Codex CLI** · [Catalog](../README-codex.md) · "
             f"[Shared source](../../{source})\n>\n"
             f"> Use `codex-ollama` or `codex-openai`. Route {scope} through "
             "`$recon` and record the applicable checks in `$spec-verify`.\n")
    return header + "\n---\n\n" + intro[0] + "\n\n" + guide + "\n" + intro[1].lstrip()


def generate():
    catalog = json.loads((ROOT / "manifest.json").read_text())
    catalog["set"] += "-codex"
    index = [
        "# Codex playbook catalog", "",
        "[Install](../INSTALL-codex.md) · [Provider commands](../CLAUDE_CODE_ROUTING_MODELS_OLLAMA-codex.md) · "
        "[Manifest](../manifest-codex.json) · [Maintenance](../NEW_UPDATE_PLAYBOOK-codex.md)", "",
        "Start with [MASTER §3](playbooks/PLAYBOOK_MASTER-codex.md). "
        "The IDs and dependencies match the shared catalog. "
        "The CLI guides retain their original IDs so existing routing continues to work.", "",
        "| Playbook | Layer | Version | Status |", "| --- | --- | --- | --- |"]
    files = {}
    ids = {entry["id"] for entry in catalog["playbooks"]}
    for entry in catalog["playbooks"]:
        pid = entry["id"]
        source = entry["file"]
        if source != f"PLAYBOOK_{pid}.md" or not re.fullmatch(r"[A-Z0-9_]+", pid):
            raise ValueError(f"Unexpected playbook path: {source}")
        path = OUTPUT / source.replace(".md", "-codex.md")
        routing = entry["appliesTo"]
        paths = [p.replace(".claude/", ".codex/").replace("CLAUDE.md", "AGENTS.md").replace(
            "scripts/claude-kit/", "scripts/codex-kit/") for p in routing.get("paths", [])]
        if ".codex/**" in paths:
            paths.append(".agents/skills/**")
        routing["paths"] = list(dict.fromkeys(paths))
        routing["keywords"] = [k.replace("claude code", "codex cli") for k in routing.get("keywords", [])]
        if pid in AUTHORED:
            text = path.read_text()
        else:
            text = edition(entry, source)
        header = text.split("---", 2)[1]
        meta = dict(line.split(": ", 1) for line in header.splitlines() if ": " in line)
        if meta.get("id") != pid or meta.get("version") != entry["version"]:
            raise ValueError(f"Wrong ID or version: {path.name}")
        dependencies = {d.strip() for d in meta["depends_on"].strip("[]").split(",") if d.strip()}
        if dependencies - ids or dependencies != set(entry["depends_on"]):
            raise ValueError(f"Unknown or inconsistent dependencies in {pid}")
        entry["file"] = path.relative_to(ROOT).as_posix()
        files[path] = text
        index.append(f"| [{pid}](playbooks/{path.name}) | {entry['layer']} | "
                     f"{entry['version']} | {meta['status']} |")
    files[ROOT / "codex/README-codex.md"] = "\n".join(index) + "\n"
    files[ROOT / "manifest-codex.json"] = json.dumps(catalog, ensure_ascii=False, indent=2) + "\n"
    return files


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="report stale files without writing")
    args = parser.parse_args()
    files = generate()
    issues = []
    for path, text in files.items():
        if path.is_symlink() or path.parent.is_symlink():
            raise ValueError(f"Unsafe output: {path}")
        if not path.is_file() or path.read_text() != text:
            if args.check:
                issues.append(f"out of date: {path.name}")
            else:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(text)
        for link in LINK.findall(text):
            if "://" in link:
                continue
            target = (path.parent / link).resolve()
            if target not in files and not target.is_file():
                issues.append(f"{path.name}: unresolved link {link}")
    for path in OUTPUT.glob("*.md"):
        if path not in files:
            issues.append(f"unlisted edition: {path.name}")
    for issue in issues:
        print(issue, file=sys.stderr)
    print(f"Codex playbooks: {len(files) - 2} editions, {len(issues)} issues")
    return int(bool(issues))


if __name__ == "__main__":
    sys.exit(main())
