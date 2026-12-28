"""Render native Codex files from the versioned kit and optional stack sources."""

import json
import re
import runpy
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
KIT = ROOT / "kit"
PORT = KIT / "codex"
SHARED = ROOT / "scripts/claude-kit"
sys.path.insert(0, str(SHARED))
from kit_check import body_of, frontmatter

STACKS = runpy.run_path(str(SHARED / "generate-playbook-rules.py"))["KITS"]
TEMPLATES = {"spec-new": "spec", "spec-plan": "plan", "spec-tasks": "tasks"}


def adapt(text):
    for source, target in (
        (".claude/skills/", ".agents/skills/"), ("CLAUDE.md", "AGENTS.md"),
        ("CREDITS.md", "CREDITS-codex.md"), ("--agent claude-code", "--agent codex"),
        (".claude/learnings.jsonl", ".codex/learnings-codex.jsonl"),
        ("see the `/graphify`", "see the `$graphify`"),
        (".claude", ".codex"), ("Claude Code", "Codex CLI"),
        ("with the Agent tool: `subagent_type: code-scout`", "to the `code-scout` subagent"),
        ("WebFetch", "web search"), ("WebSearch", "web search"),
        ("§19.3's allowlist", "§19.3's permissions review"),
        ("blueprint-lint.py", "blueprint-lint-codex.py --codex"),
        ("rules/playbooks.md", "rules/playbooks-codex.md"),
    ):
        text = text.replace(source, target)
    text = re.sub(r"`/(spec-\w+|tdd-cycle|blueprint|retro|kit-audit|recon|learn|review|plan|spec|tdd)(?=[` ])",
                  r"`$\1", text)
    return re.sub(r"\b(PLAYBOOK_[A-Z0-9_]+)\.md\b", r"\1-codex.md", text)


def blueprint(dest, files, body):
    assets = dest / "assets"
    source = KIT / "templates/blueprint"
    template = (source / "blueprint.md").read_text()
    before = template.index("## 17. Model Routing")
    after = template.index("### 19.6")
    section = (PORT / "templates/workspace-codex.md").read_text()
    files[assets / "blueprint-codex.md"] = adapt(template[:before] + section + "\n" + template[after:])
    files[assets / "tasks-codex.md"] = (source / "tasks.md").read_text()
    files[dest / "scripts/blueprint-lint-codex.py"] = (SHARED / "blueprint-lint.py").read_text()
    body = body.replace("~/ai-coding-playbook/PLAYBOOK_BLUEPRINT.md",
                        "~/ai-coding-playbook/codex/playbooks/PLAYBOOK_BLUEPRINT.md")
    start = body.index("3. **Compose from the templates**")
    end = body.index("   `blueprint-validator` and loop", start)
    body = body[:start] + """3. **Compose from the templates** in [assets](assets/blueprint-codex.md).
   Follow the 20 sections and [task schema](assets/tasks-codex.md). Include
   `epics/NN-<name>.md` and `workspace/AGENTS.md` in bundles. Emit native
   `.agents/skills/` and `.codex/agents/` when needed. Preserve the Series fit
   line in §2. Never grant permissions or trust on the operator's behalf.
4. **Validate.** From the skill directory run
   `python3 scripts/blueprint-lint-codex.py --codex <path>`, then dispatch
""" + body[end:]
    body = re.sub(r"(?m)^\| Templates \|.*$", "| Templates | `assets/` | Use the 20-section outline. |", body)
    body = re.sub(r"(?m)^\| Linter \|.*$", "| Linter | `scripts/blueprint-lint-codex.py --codex` | §5 checklist |", body)
    body = re.sub(r"(?m)^\| Cost \|.*$", "| Usage | `.codex/costs-codex.json` when enabled |", body)
    return body.replace("`claude-code-cli-cost-tracker` (`cccost`, spend)",
                        "`.codex/costs-codex.json` (reported token counts)").replace(
                            "`CLAUDE.md`/`AGENTS.md`", "`AGENTS.md`")


def skill(path, dest, files, shared):
    meta, text = frontmatter(path)
    name = path.parent.name
    body = body_of(text)
    if shared and name in TEMPLATES:
        template = TEMPLATES[name]
        asset = Path(f"assets/{template}-codex.md")
        files[dest / asset] = (KIT / f"templates/sdd/{template}.md").read_text()
        title, procedure = body.split("## Procedure\n", 1)
        body = (title.strip().splitlines()[0] + "\n\n"
                f"Use `specs/_templates/{template}.md` if present, then "
                f"[the bundled template]({asset.as_posix()}).\n\n## Procedure\n" + procedure)
    if shared and name == "blueprint":
        body = blueprint(dest, files, body)
    if shared and name == "kit-audit":
        body = (PORT / "skills/kit-audit-codex.md").read_text()
    if shared and name == "retro":
        files[dest / "assets/lessons-codex.md"] = (KIT / "templates/sdd/lessons.md").read_text()
        body = body.replace("~/.claude/templates/sdd/lessons.md", "assets/lessons-codex.md")
    description = json.dumps(adapt(meta["description"]), ensure_ascii=False)
    files[dest / "SKILL.md"] = (f"---\nname: {name}\ndescription: {description}\n---\n\n"
                                + adapt(body).strip() + "\n")
    if meta.get("disable-model-invocation") == "true":
        files[dest / "agents/openai.yaml"] = "policy:\n  allow_implicit_invocation: false\n"
    credit = path.with_name("CREDITS.md")
    if credit.is_file():
        files[dest / "CREDITS-codex.md"] = credit.read_text()


def agent(path):
    meta, text = frontmatter(path)
    name = path.stem
    body = body_of(text)
    if name == "kit-curator":
        body = (PORT / "agents/kit-curator-codex.md").read_text()
    if name == "playbook-reviewer":
        body = body.replace("manifest.json", "manifest-codex.json")
    if name == "playbook-curator":
        body = body.replace("settings.json", "config.toml")
        body += ("\nFor Codex editions, follow `NEW_UPDATE_PLAYBOOK-codex.md`. "
                 "Run `python3 scripts/codex-kit/generate-playbooks-codex.py --check` "
                 "and include the generated catalog in the review.\n")
    fields = {"name": name, "description": adapt(meta["description"]),
              "developer_instructions": adapt(body).strip()}
    toml = "".join(f"{key} = {json.dumps(value, ensure_ascii=False)}\n" for key, value in fields.items())
    if name in ("advisor", "code-scout", "playbook-reviewer", "stack-researcher", "blueprint-validator"):
        toml += 'sandbox_mode = "read-only"\n'
    if name == "advisor":
        toml += "\n[features]\nshell_tool = false\n"
    return toml


def bundled_playbooks():
    """Keep the catalog navigable outside the checkout, including sibling parts."""
    sources = {
        ROOT / name for name in (
            "manifest-codex.json", "codex/README-codex.md", "INSTALL-codex.md",
            "NEW_UPDATE_PLAYBOOK-codex.md", "verify-register-codex.md",
            "CLAUDE_CODE_ROUTING_MODELS_OLLAMA-codex.md",
        )
    }
    sources.update((ROOT / "codex/playbooks").glob("PLAYBOOK_*-codex.md"))
    for path in sorted(sources):
        content = path.read_text()
        if path.suffix == ".md":
            def checkout_link(match):
                target = (path.parent / match[1]).resolve()
                if target in sources or not target.is_relative_to(ROOT):
                    return match[0]
                relative = target.relative_to(ROOT).as_posix()
                return f"](https://github.com/Facta-Dev/ai-coding-playbook/blob/main/{relative})"

            content = re.sub(r"\]\((?!https?://|#)([^()\s#]+)\)", checkout_link, content)
        yield path.relative_to(ROOT), content


def render(root, codex, user=False, stack=None, stack_only=False):
    """Return an install plan. Only the bundled templates supply stack code."""
    files = {}
    if user:
        files[codex / "scripts/kit_check-codex.py"] = Path(__file__).with_name("kit_check-codex.py").read_text()
    guidance = (codex if user else root) / "AGENTS.md"
    if not guidance.exists():
        files[guidance] = (PORT / "AGENTS-codex.md").read_text()
        if not user and (root / "CLAUDE.md").is_file():
            files[guidance] += "\nRead CLAUDE.md for this project's commands and conventions.\n"
    sources = [] if stack_only else [KIT]
    if stack:
        sources.append(ROOT / stack / ".claude")
    for source in sources:
        for path in sorted((source / "skills").glob("*/SKILL.md")):
            dest = root / ".agents/skills" / path.parent.name
            skill(path, dest, files, source == KIT)
        for path in sorted((source / "agents").rglob("*.md")):
            target = codex / "agents" / f"{path.stem}-codex.toml"
            if target in files:
                raise ValueError(f"Duplicate agent name: {path.stem}")
            files[target] = agent(path)
        for path in sorted((source / "rules").glob("*.md")):
            text = path.read_text()
            if path.stem == "memory-ops":
                text = re.sub(r"(?m)^- Cost is recorded,.*$",
                              "- Review per-model counts in `.codex/costs-codex.json` after "
                              "completed requests. The hook only records reported tokens.", text)
            files[codex / "rules" / f"{path.stem}-codex.md"] = adapt(text)
    if stack:
        rules = sorted(path.name for path in files if path.parent == codex / "rules")
        folder = root / ".agents/skills/playbooks"
        files[folder / "SKILL.md"] = (
            "---\nname: playbooks\n"
            f"description: Route edits and reviews in this {stack} project to the applicable "
            "stack and cross-cutting playbooks before implementation.\n---\n\n"
            "Read the applicable files in `.codex/rules/`. Match each `paths` list "
            "against the files being changed. Open the [offline catalog](references/codex/README-codex.md) "
            "and [manifest](references/manifest-codex.json). Resolve the manifest's paths relative "
            "to `references/` and load only the applicable sections.\n\n"
            + "".join(f"- `{r}`\n" for r in rules))
        # Instantiate visible template placeholders without changing the stack source.
        slug = re.sub(r"[^A-Za-z0-9_.-]+", "-", root.name).strip("-") or "app"
        prefix = re.sub(r"[^A-Z0-9]", "_", slug.upper())
        files = {path: text.replace("<app>", slug).replace("<APP>", prefix)
                 for path, text in files.items()}
        for relative, content in bundled_playbooks():
            files[folder / "references" / relative] = content
    return files
