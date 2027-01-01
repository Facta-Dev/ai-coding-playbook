#!/usr/bin/env python3
"""Deterministic structural checks for an emitted blueprint.

Enforces the machine subset of PLAYBOOK_BLUEPRINT.md §5 (checks M1-M10):
section inventory, the per-step field contract, EARS criteria, banned vague
terms, surviving placeholders, Verify/Checkpoint blocks, bundle integrity and
verify path closure, the Non-Goals fence, the migration-parity trigger, and the
§2 series-fit citation (kit and Beautiful repository as a pair, or EXCEPTION).
Judgment checks stay with the `blueprint-validator` agent.

Usage:
    python3 scripts/claude-kit/blueprint-lint.py PATH [--json]
    python3 scripts/claude-kit/blueprint-lint.py --self-test

Exit codes: 0 = clean, 1 = warnings only, 2 = errors present.
"""
from __future__ import annotations

import argparse
import ast
import fnmatch
import json
import re
import sys
import tempfile
from pathlib import Path

SECTION = re.compile(r"^##\s+(\d{1,2})\.\s", re.M)
STEP = re.compile(r"^####\s+Step\s+(\d{1,2})\b", re.M)
TAG = re.compile(r"git tag (step-\d{2}-[a-z0-9][a-z0-9-]*)")
TAG_FIELD = re.compile(r"^step-\d{2}-[a-z0-9][a-z0-9-]*$")
EARS = re.compile(r"\bWHEN\b.+\bTHE SYSTEM SHALL\b", re.I)
BANNED = re.compile(
    r"\b(works|looks right|is implemented|is wired up|is complete|"
    r"functions as expected|properly handles)\b",
    re.I,
)
MARKER = re.compile(r"\[NEEDS CLARIFICATION|\bTODO\b|\bTBD\b")
BRACE = re.compile(r"(?<!\$)\{([^{}\n]{1,80})\}")
FENCE = re.compile(r"```(?:sh|bash)\b(.*?)```", re.S)
PATH_TOKEN = re.compile(
    r"(?<![\w:/.])"
    r"(?:\./)?[\w.-]+(?:/[\w.*-]+)+"
    r"\.(?:ts|tsx|js|jsx|mjs|cjs|py|go|rs|java|kt|swift|json|md|yml|yaml|"
    r"toml|sql|sh|css|html|xml|lock|txt|env)\b"
)
FIELDS = ("**Do**", "**Done when**", "**Verify**", "**Checkpoint**")
EXPECTED_SECTIONS = set(range(1, 21))
TASK_FIELDS = {
    "id", "title", "epic", "dependencies", "priority", "acceptance",
    "verify", "checkpoint", "files", "status",
}
STATUSES = {"pending", "in_progress", "done"}
SERIES_PAIRS = {
    "golang": "beautiful-go",
    "rust": "beautiful-rust",
    "nodejs": "beautiful-nodejs",
    "python": "beautiful-python",
    "java": "beautiful-j2ee",
    "extension": "beautiful-extension",
    "desktop": "beautiful-qt",
    "desktop-electron": "beautiful-electron",
    "frontend-mobile": "beautiful-react-native",
    "mobile-android": "beautiful-android",
    "mobile-ios": "beautiful-ios",
    "frontend": "beautiful-react",
    "cli": "beautiful-cli",
    "cli-rust": "beautiful-cli-rust",
    "devops-frontend": "beautiful-devops-frontend",
    "desktop-gpui": "beautiful-desktop-gpui",
}
SERIES_BY_BEAUTIFUL = {value: key for key, value in SERIES_PAIRS.items()}
SERIES_LINE = re.compile(r"\*\*Series fit:\*\*\s*(.+)")
EXCEPTION = re.compile(r"\bEXCEPTION\b\s*[:\-—]?\s*(.*)")

errors: list[str] = []
warnings: list[str] = []


def err(check: str, message: str) -> None:
    errors.append(f"{check}: {message}")


def warn(check: str, message: str) -> None:
    warnings.append(f"{check}: {message}")


def section_spans(text: str) -> dict[int, str]:
    spans: dict[int, str] = {}
    matches = list(SECTION.finditer(text))
    for index, match in enumerate(matches):
        end = matches[index + 1].start() if index + 1 < len(matches) else len(text)
        spans[int(match.group(1))] = text[match.start():end]
    return spans


def step_blocks(section_nine: str) -> list[tuple[int, str]]:
    blocks: list[tuple[int, str]] = []
    matches = list(STEP.finditer(section_nine))
    for index, match in enumerate(matches):
        end = matches[index + 1].start() if index + 1 < len(matches) else len(section_nine)
        blocks.append((int(match.group(1)), section_nine[match.start():end]))
    return blocks


def check_steps(section_nine: str) -> None:
    blocks = step_blocks(section_nine)
    if not blocks:
        err("M2", "no `#### Step N` block found in section 9")
        return
    for number, block in blocks:
        for field in FIELDS:
            if field not in block:
                err("M2", f"step {number}: missing {field}")
        if "**Done when**" in block and "**Verify**" in block:
            criteria_text = block.split("**Done when**", 1)[1].split("**Verify**", 1)[0]
            criteria = [
                line.strip()
                for line in criteria_text.splitlines()
                if re.match(r"^\s*-\s*\[[ x]\]", line)
            ]
            if not criteria:
                err("M3", f"step {number}: no acceptance criteria")
            elif len(criteria) > 6:
                err("M3", f"step {number}: {len(criteria)} criteria (max 6)")
            elif len(criteria) < 2:
                warn("M3", f"step {number}: 1 criterion (contract asks for 2-6)")
            for criterion in criteria:
                if not EARS.search(criterion):
                    err("M3", f"step {number}: criterion is not EARS: {criterion[:70]}")
                if BANNED.search(criterion):
                    err("M4", f"step {number}: banned vague term: {criterion[:70]}")
        if "**Verify**" in block:
            verify_text = block.split("**Verify**", 1)[1]
            if "**Checkpoint**" in verify_text:
                verify_text = verify_text.split("**Checkpoint**", 1)[0]
            if not FENCE.search(verify_text):
                err("M6", f"step {number}: Verify is not a ```sh/```bash block")
        if "**Checkpoint**" in block:
            checkpoint_text = block.split("**Checkpoint**", 1)[1]
            if not TAG.search(checkpoint_text):
                err("M6", f"step {number}: Checkpoint has no `git tag step-NN-slug`")


def check_non_goals(section_one: str) -> None:
    lines = section_one.splitlines()
    fence_index = None
    for index, line in enumerate(lines):
        if index == 0 and line.lstrip().startswith("#"):
            continue  # the section heading itself contains "Non-Goals"
        if re.search(r"non-goals", line, re.I) and not line.lstrip().startswith("#"):
            fence_index = index
    if fence_index is None:
        err("M8", "section 1 has no Non-Goals fence")
        return
    tail = lines[fence_index + 1:]
    rows = 0
    table: list[str] = []
    for line in tail:
        if line.strip().startswith("|"):
            table.append(line)
        elif table:
            break
    if table:
        separator = len(table) > 1 and re.fullmatch(r"\|[\s:|-]+\|", table[1].strip())
        rows = max(len(table) - (2 if separator else 1), 0)
    else:
        fence_indent = len(lines[fence_index]) - len(lines[fence_index].lstrip())
        labelled = bool(re.match(r"^\s*[-*]\s+\*\*", lines[fence_index]))
        for line in tail:
            match = re.match(r"^(\s*)[-*]\s+\S", line)
            if match:
                indent = len(match.group(1))
                if labelled:
                    if indent > fence_indent:
                        rows += 1
                    elif indent == fence_indent:
                        break
                    continue
                rows += 1
            elif line.strip():
                break
    if rows < 5:
        err("M8", f"Non-Goals has {rows} rows (minimum 5)")


def is_placeholder(content: str) -> bool:
    text = content.strip()
    if not re.search(r"[A-Za-z]", text):
        return False
    if text.startswith(("'", '"', "$")):
        return False  # JSON bodies and shell expansions are not placeholders
    if "," in text and re.fullmatch(
        r"[A-Za-z_?][\w?.]*(?:\s*,\s*[A-Za-z_?][\w?.]*)+", text
    ):
        return False  # an inline object shape, e.g. { code, message } or {tenantId, roles}
    if " " in text:
        return True  # natural-language instruction, e.g. {literal command}
    if re.fullmatch(r"[A-Z][A-Z0-9_]*", text):
        return True  # {PROJECT_NAME}, {N}, {NN}
    return bool(re.fullmatch(r"[a-z][a-z0-9-]{1,30}", text))  # {slug}, {trigger}


def check_markers(text: str) -> None:
    for match in MARKER.finditer(text):
        line = text.count("\n", 0, match.start()) + 1
        err("M5", f"line {line}: surviving marker `{match.group(0)}`")
    for match in BRACE.finditer(text):
        if is_placeholder(match.group(1)):
            line = text.count("\n", 0, match.start()) + 1
            err("M5", f"line {line}: surviving template token `{match.group(0)}`")


def check_series_fit(section_two: str) -> None:
    match = SERIES_LINE.search(section_two)
    if not match:
        warn("M10", "section 2 has no **Series fit:** line")
        return
    line = match.group(1).strip()
    exception = EXCEPTION.search(line)
    if exception:
        reason = exception.group(1).strip()
        if len(re.sub(r"\s+", "", reason)) < 20:
            err("M10", "Series fit EXCEPTION has no reason")
        return
    tokens = re.findall(r"`([^`]+)`", line)
    kits = [token for token in tokens if token in SERIES_PAIRS]
    beauties = [token for token in tokens if token in SERIES_BY_BEAUTIFUL]
    for token in tokens:
        if token not in SERIES_PAIRS and token not in SERIES_BY_BEAUTIFUL:
            warn("M10", f"unrecognized series token `{token}`")
    if not kits and not beauties:
        err("M10", "Series fit names no kit and no Beautiful repository and states no EXCEPTION")
        return
    for kit in kits:
        if SERIES_PAIRS[kit] not in beauties:
            err("M10", f"kit `{kit}` cited without `{SERIES_PAIRS[kit]}`")
    for beauty in beauties:
        if SERIES_BY_BEAUTIFUL[beauty] not in kits:
            err("M10", f"`{beauty}` cited without its kit `{SERIES_BY_BEAUTIFUL[beauty]}`")


def check_migration(spans: dict[int, str], full_text: str) -> None:
    trigger_text = spans.get(1, "") + spans.get(9, "")
    needed = False
    for line in trigger_text.splitlines():
        if not re.search(r"migrat|cutover", line, re.I):
            continue
        if re.search(r"\b(no|not|never|without)\b[^.]*\b(migrat|cutover)", line, re.I):
            continue  # a negation is not a migration
        if "NOT APPLICABLE" in line:
            continue
        needed = True
        break
    if needed and "### 9.1" not in full_text:
        err("M9", "migration described but section 9.1 is missing")


def read_tasks(bundle: Path) -> list[dict]:
    path = bundle / "tasks.json"
    if not path.is_file():
        err("M7", "bundle has no tasks.json")
        return []
    try:
        data = json.loads(path.read_text())
    except ValueError as exc:
        err("M7", f"tasks.json is invalid JSON: {exc}")
        return []
    if not isinstance(data, list):
        err("M7", "tasks.json is not a JSON array")
        return []
    if not data:
        err("M7", "tasks.json is empty")
        return []
    tasks: list[dict] = []
    for item in data:
        if not isinstance(item, dict):
            err("M7", "tasks.json contains a non-object entry")
        else:
            tasks.append(item)
    return tasks


def check_tasks(tasks: list[dict], bundle: Path) -> None:
    ids = {str(task.get("id")) for task in tasks}
    by_id = {str(task.get("id")): task for task in tasks}
    for task in tasks:
        tid = str(task.get("id", "<missing>"))
        missing = TASK_FIELDS - set(task)
        if missing:
            err("M7", f"task {tid}: missing fields {sorted(missing)}")
            continue
        if not re.match(r"^E\d+-T\d+$", tid):
            err("M7", f"task {tid}: id must match E{n}-T{n}")
        if task["status"] not in STATUSES:
            err("M7", f"task {tid}: invalid status {task['status']!r}")
        if not isinstance(task["verify"], list) or not task["verify"]:
            err("M7", f"task {tid}: verify must be a non-empty array")
        elif not all(isinstance(item, str) for item in task["verify"]):
            err("M7", f"task {tid}: verify entries must be strings")
        if not isinstance(task["acceptance"], list) or not task["acceptance"]:
            err("M7", f"task {tid}: acceptance must be a non-empty array")
        elif len(task["acceptance"]) > 6:
            err("M7", f"task {tid}: {len(task['acceptance'])} acceptance criteria (max 6)")
        else:
            for criterion in task["acceptance"]:
                text = str(criterion)
                if not EARS.search(text):
                    err("M3", f"task {tid}: acceptance is not EARS: {text[:60]}")
                if BANNED.search(text):
                    err("M4", f"task {tid}: banned vague term: {text[:60]}")
        for dep in task["dependencies"]:
            if dep not in ids:
                err("M7", f"task {tid}: dependency {dep} does not exist")
        if not TAG_FIELD.match(str(task["checkpoint"])):
            err("M7", f"task {tid}: checkpoint must be step-NN-slug")
        if len(task["files"]) > 5:
            warn("M7", f"task {tid}: {len(task['files'])} files (max 5)")
    ordered = list(by_id)
    visiting: set[str] = set()
    done: set[str] = set()

    def visit(node: str) -> bool:
        if node in done:
            return True
        if node in visiting:
            return False
        visiting.add(node)
        for dep in by_id[node].get("dependencies", []):
            if dep in by_id and not visit(dep):
                return False
        visiting.discard(node)
        done.add(node)
        return True

    for node in ordered:
        if not visit(node):
            err("M7", f"task graph has a cycle through {node}")
            break


def closure_patterns(tasks: list[dict], bundle: Path) -> list[str]:
    patterns: list[str] = []
    for task in tasks:
        patterns.extend(str(item) for item in task.get("files", []))
    workspace = bundle / "workspace"
    if workspace.is_dir():
        for path in workspace.rglob("*"):
            if path.is_file():
                patterns.append(path.relative_to(workspace).as_posix())
    return patterns


def check_path_closure(tasks: list[dict], bundle: Path) -> None:
    patterns = closure_patterns(tasks, bundle)
    seen: set[tuple[str, str]] = set()
    for task in tasks:
        for command in task.get("verify", []):
            for match in PATH_TOKEN.finditer(str(command)):
                token = match.group(0).lstrip("./")
                key = (str(task.get("id")), token)
                if key in seen:
                    continue
                seen.add(key)
                if not any(fnmatch.fnmatch(token, pattern) or token == pattern for pattern in patterns):
                    err("M7", f"task {task.get('id')}: verify path authored nowhere: {token}")


def check_single_file_closure(text: str) -> None:
    body = FENCE.sub("", text)
    for fence in FENCE.finditer(text):
        for match in PATH_TOKEN.finditer(fence.group(1)):
            token = match.group(0).lstrip("./")
            if token not in body:
                warn("M7", f"path appears only in Verify: {token}")


def check_bundle(bundle: Path, text: str, codex: bool = False) -> None:
    tasks = read_tasks(bundle)
    if tasks:
        check_tasks(tasks, bundle)
        check_path_closure(tasks, bundle)
    workspace = bundle / "workspace"
    files = ("AGENTS.md",) if codex else ("CLAUDE.md", "AGENTS.md", ".claude/settings.json")
    for required in files:
        if not (workspace / required).is_file():
            err("M7", f"workspace/{required} is missing")
    if list(workspace.rglob("commands")) if workspace.is_dir() else []:
        for path in workspace.rglob("commands"):
            if ".claude" in path.parts or (codex and ".codex" in path.parts):
                err("M7", f"workspace emits a commands directory: {path.relative_to(bundle)}")
                break
    if not list((bundle / "epics").glob("*.md")) if (bundle / "epics").is_dir() else True:
        err("M7", "bundle has no epics/*.md")


def check_text(text: str) -> dict[int, str]:
    spans = section_spans(text)
    missing = EXPECTED_SECTIONS - set(spans)
    if missing:
        err("M1", f"missing numbered sections {sorted(missing)}")
    check_steps(spans.get(9, ""))
    if 1 in spans:
        check_non_goals(spans[1])
    if 2 in spans:
        check_series_fit(spans[2])
    check_markers(text)
    check_migration(spans, text)
    return spans


def lint(path: Path, codex: bool = False) -> tuple[list[str], list[str]]:
    errors.clear()
    warnings.clear()
    if path.is_dir():
        document = path / "blueprint.md"
        if not document.is_file():
            err("M7", f"{path} has no blueprint.md")
            return errors, warnings
        text = document.read_text(errors="replace")
        check_text(text)
        check_bundle(path, text, codex)
    else:
        text = path.read_text(errors="replace")
        check_text(text)
        check_single_file_closure(text)
    return list(errors), list(warnings)


def run(path: Path, codex: bool = False) -> int:
    lint_errors, lint_warnings = lint(path, codex)
    for message in lint_errors:
        print(f"ERROR {message}")
    for message in lint_warnings:
        print(f"WARN  {message}")
    if lint_errors:
        print(f"blueprint-lint: FAIL — {len(lint_errors)} error(s), {len(lint_warnings)} warning(s).")
        return 2
    if lint_warnings:
        print(f"blueprint-lint: PASS with {len(lint_warnings)} warning(s).")
        return 1
    print("blueprint-lint: PASS — 0 errors, 0 warnings.")
    return 0


VALID_STEP = """#### Step 1 — Scaffold the project

**Do**
Create `package.json` and `src/app.ts`.

**Done when**
- [ ] WHEN `pnpm install` runs THE SYSTEM SHALL exit 0.
- [ ] WHEN `pnpm test tests/smoke.test.ts` runs THE SYSTEM SHALL report zero failures.

**Verify**
```bash
pnpm install                    # expect: exit 0
pnpm test tests/smoke.test.ts   # expect: exit 0
```

**Checkpoint**
```bash
git add -A && git commit -m "step 1: scaffold"
git tag step-01-scaffold
```
"""


def make_blueprint(
    *,
    sections: int = 20,
    non_goals: int = 5,
    step: str = VALID_STEP,
    extra: str = "",
    migration: bool = False,
    migration_text: str = "This is a database migration.",
    parity: bool = False,
    non_goals_style: str = "table",
    series_fit: str | None = "kit `nodejs` · beautiful `beautiful-nodejs`",
) -> str:
    parts = ["# Demo — Blueprint\n"]
    parts.append("## 1. Project Overview & Non-Goals\n")
    if migration:
        parts.append(migration_text + "\n")
    if non_goals_style == "nested":
        parts.append("- **Non-Goals** — the scope fence.\n")
        for index in range(non_goals):
            parts.append(f"  - Non-goal {index + 1}\n")
    elif non_goals_style == "flat":
        parts.append("Non-Goals:\n")
        for index in range(non_goals):
            parts.append(f"- Non-goal {index + 1}\n")
    else:
        parts.append("Non-Goals:\n\n| # | Out of scope |\n|---|---|\n")
        for index in range(non_goals):
            parts.append(f"| {index + 1} | Non-goal {index + 1} |\n")
    parts.append("\n")
    for number in range(2, sections + 1):
        parts.append(f"## {number}. Section {number}\n\nContent.\n\n")
        if number == 2 and series_fit is not None:
            parts.append(f"**Series fit:** {series_fit}\n\n")
        if number == 9:
            parts.append(step + "\n")
            if parity:
                parts.append("### 9.1 Parity and cutover\n\nParity set, harness, cutover, kill switch.\n\n")
    parts.append(extra)
    return "".join(parts)


def make_bundle(root: Path, *, with_tasks: bool = True, commands_dir: bool = False) -> Path:
    bundle = root / "demo"
    (bundle / "epics").mkdir(parents=True)
    (bundle / "epics" / "01-foundation.md").write_text("# Epic 1\n")
    workspace = bundle / "workspace" / ".claude"
    workspace.mkdir(parents=True)
    (bundle / "workspace" / "CLAUDE.md").write_text("# Project\n")
    (bundle / "workspace" / "AGENTS.md").write_text("# Project\n")
    (workspace / "settings.json").write_text("{}\n")
    if commands_dir:
        (workspace / "commands").mkdir()
        (workspace / "commands" / "ship.md").write_text("# ship\n")
    (bundle / "blueprint.md").write_text(make_blueprint(step=VALID_STEP.replace("tests/smoke.test.ts", "tests/smoke.test.ts")))
    if with_tasks:
        tasks = [
            {
                "id": "E1-T1",
                "title": "Scaffold project",
                "epic": "01-foundation",
                "dependencies": [],
                "priority": "p0",
                "acceptance": [
                    "WHEN `pnpm install` runs THE SYSTEM SHALL exit 0.",
                    "WHEN `pnpm test tests/smoke.test.ts` runs THE SYSTEM SHALL report zero failures.",
                ],
                "verify": ["pnpm install", "pnpm test tests/smoke.test.ts"],
                "checkpoint": "step-01-scaffold",
                "files": ["package.json", "src/app.ts", "tests/smoke.test.ts"],
                "status": "pending",
            }
        ]
        (bundle / "tasks.json").write_text(json.dumps(tasks, indent=2))
    return bundle


def self_test() -> int:
    failures = 0
    cases: list[tuple[str, Path, int]] = []
    with tempfile.TemporaryDirectory() as raw:
        root = Path(raw)
        valid = root / "valid.md"
        valid.write_text(make_blueprint())
        cases.append(("valid single file", valid, 0))

        missing = root / "missing-section.md"
        missing.write_text(make_blueprint(sections=19))
        cases.append(("missing section", missing, 2))

        no_verify = root / "no-verify.md"
        no_verify.write_text(make_blueprint(step=VALID_STEP.replace("**Verify**", "**Verification**")))
        cases.append(("step without Verify", no_verify, 2))

        vague = root / "vague.md"
        vague.write_text(make_blueprint(step=VALID_STEP.replace(
            "WHEN `pnpm test tests/smoke.test.ts` runs THE SYSTEM SHALL report zero failures.",
            "WHEN the tests run THE SYSTEM SHALL looks right.")))
        cases.append(("vague criterion", vague, 2))

        earless = root / "earless.md"
        earless.write_text(make_blueprint(step=VALID_STEP.replace(
            "WHEN `pnpm install` runs THE SYSTEM SHALL exit 0.", "The install exits 0.")))
        cases.append(("non-EARS criterion", earless, 2))

        marker = root / "marker.md"
        marker.write_text(make_blueprint(extra="[NEEDS CLARIFICATION: who owns the keys?]\n"))
        cases.append(("surviving marker", marker, 2))

        short = root / "short-non-goals.md"
        short.write_text(make_blueprint(non_goals=2))
        cases.append(("short Non-Goals", short, 2))

        nested_short = root / "nested-short.md"
        nested_short.write_text(make_blueprint(non_goals=3, non_goals_style="nested"))
        cases.append(("short nested Non-Goals", nested_short, 2))

        nested_ok = root / "nested-ok.md"
        nested_ok.write_text(make_blueprint(non_goals=5, non_goals_style="nested"))
        cases.append(("valid nested Non-Goals", nested_ok, 0))

        flat_ok = root / "flat-ok.md"
        flat_ok.write_text(make_blueprint(non_goals=5, non_goals_style="flat"))
        cases.append(("valid flat Non-Goals", flat_ok, 0))

        tagless = root / "tagless.md"
        tagless.write_text(make_blueprint(step=VALID_STEP.replace("git tag step-01-scaffold", "git tag first")))
        cases.append(("bad checkpoint tag", tagless, 2))

        migration = root / "migration.md"
        migration.write_text(make_blueprint(migration=True))
        cases.append(("migration without 9.1", migration, 2))

        migration_ok = root / "migration-ok.md"
        migration_ok.write_text(make_blueprint(migration=True, parity=True))
        cases.append(("migration with 9.1", migration_ok, 0))

        negated = root / "negated-migration.md"
        negated.write_text(make_blueprint(
            migration=True, migration_text="No database migration is in scope."))
        cases.append(("negated migration", negated, 0))

        bundle = make_bundle(root / "bundles")
        cases.append(("valid bundle", bundle, 0))

        no_tasks = make_bundle(root / "no-tasks", with_tasks=False)
        cases.append(("bundle without tasks.json", no_tasks, 2))

        commands = make_bundle(root / "commands", commands_dir=True)
        cases.append(("bundle with .claude/commands", commands, 2))

        bad_closure = root / "bad-closure"
        bad_closure.mkdir()
        (bad_closure / "blueprint.md").write_text(make_blueprint(
            step=VALID_STEP.replace("pnpm test tests/smoke.test.ts", "pnpm test tests/orphan.test.ts")))
        tasks = json.loads((root / "bundles" / "demo" / "tasks.json").read_text())
        tasks[0]["verify"] = ["pnpm test tests/orphan.test.ts"]
        (bad_closure / "tasks.json").write_text(json.dumps(tasks))
        (bad_closure / "epics").mkdir()
        (bad_closure / "epics" / "01.md").write_text("# epic\n")
        (bad_closure / "workspace" / ".claude").mkdir(parents=True)
        (bad_closure / "workspace" / "CLAUDE.md").write_text("# Project\n")
        (bad_closure / "workspace" / "AGENTS.md").write_text("# Project\n")
        (bad_closure / "workspace" / ".claude" / "settings.json").write_text("{}\n")
        cases.append(("verify path authored nowhere", bad_closure, 2))

        non_ears = make_bundle(root / "non-ears")
        tasks = json.loads((non_ears / "tasks.json").read_text())
        tasks[0]["acceptance"] = ["The install works."]
        (non_ears / "tasks.json").write_text(json.dumps(tasks))
        cases.append(("tasks acceptance not EARS", non_ears, 2))

        object_shapes = root / "object-shapes.md"
        object_shapes.write_text(make_blueprint(
            extra="Errors use { code, message } and context { tenantId, roles }.\n"))
        cases.append(("inline object shapes are not placeholders", object_shapes, 0))

        real_placeholder = root / "real-placeholder.md"
        real_placeholder.write_text(make_blueprint(
            extra="Fill {Short imperative title} before emitting.\n"))
        cases.append(("real instruction placeholder", real_placeholder, 2))

        no_series = root / "no-series.md"
        no_series.write_text(make_blueprint(series_fit=None))
        cases.append(("series line missing", no_series, 1))

        no_citation = root / "no-citation.md"
        no_citation.write_text(make_blueprint(series_fit="none"))
        cases.append(("series without citation", no_citation, 2))

        kit_only = root / "kit-only.md"
        kit_only.write_text(make_blueprint(series_fit="kit `nodejs`"))
        cases.append(("kit without beautiful", kit_only, 2))

        mismatched = root / "mismatched-series.md"
        mismatched.write_text(make_blueprint(
            series_fit="kit `nodejs` · beautiful `beautiful-react`"))
        cases.append(("mismatched series pair", mismatched, 2))

        excepted = root / "series-exception.md"
        excepted.write_text(make_blueprint(
            series_fit="EXCEPTION: an internal platform outside the series"))
        cases.append(("series exception with reason", excepted, 0))

        bare_exception = root / "series-exception-bare.md"
        bare_exception.write_text(make_blueprint(series_fit="EXCEPTION"))
        cases.append(("series exception without reason", bare_exception, 2))

        for name, path, expected in cases:
            code = run(path)
            state = "ok" if code == expected else f"FAIL (wanted {expected})"
            print(f"self-test: {name}: exit {code} — {state}")
            failures += 0 if code == expected else 1
    drift = check_registry_drift()
    if drift:
        print(f"self-test: registry drift — {drift}")
        failures += 1
    else:
        print("self-test: registry drift — none (SERIES_PAIRS matches the KITS map)")
    print(f"self-test: {len(cases) - failures}/{len(cases)} passed")
    return 0 if failures == 0 else 2


def check_registry_drift() -> str | None:
    """Compare the hardcoded series pairs with the kit generator's KITS map.

    Runs only where both files are adjacent (the playbook repository, or CI); an
    installed copy under ~/.claude/scripts/ has no generator and skips.
    """
    generator = Path(__file__).resolve().parent / "generate-playbook-rules.py"
    if not generator.is_file():
        return None
    tree = ast.parse(generator.read_text(encoding="utf-8"))
    kits = None
    for node in tree.body:
        target_names: list[str] = []
        if isinstance(node, ast.Assign):
            target_names = [target.id for target in node.targets if isinstance(target, ast.Name)]
        elif isinstance(node, ast.AnnAssign) and isinstance(node.target, ast.Name):
            target_names = [node.target.id]
        if "KITS" in target_names and node.value is not None:
            kits = ast.literal_eval(node.value)
    if not isinstance(kits, dict):
        return "KITS map not found in generate-playbook-rules.py"
    pairs = {str(name): str(spec.get("implementation")) for name, spec in kits.items()}
    if pairs != SERIES_PAIRS:
        differing = {name: pairs.get(name) for name in SERIES_PAIRS
                     if pairs.get(name) != SERIES_PAIRS[name]}
        extra = sorted(set(pairs) - set(SERIES_PAIRS))
        return f"SERIES_PAIRS differs from KITS: differing={differing} extra={extra}"
    return None


def main() -> int:
    parser = argparse.ArgumentParser(description="Structural checks for an emitted blueprint.")
    parser.add_argument("path", nargs="?", help="blueprint file or bundle directory")
    parser.add_argument("--json", action="store_true", help="machine-readable output")
    parser.add_argument("--self-test", action="store_true", help="run the built-in checks")
    parser.add_argument("--codex", action="store_true", help="validate a native AGENTS.md workspace")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    if not args.path:
        parser.error("PATH is required (or use --self-test)")
    path = Path(args.path)
    if not path.exists():
        print(f"blueprint-lint: ERROR — {path} does not exist", file=sys.stderr)
        return 2
    if args.json:
        lint_errors, lint_warnings = lint(path, args.codex)
        code = 2 if lint_errors else (1 if lint_warnings else 0)
        print(json.dumps({"path": str(path), "errors": lint_errors,
                          "warnings": lint_warnings, "exit": code}, indent=2))
        return code
    return run(path, args.codex)


if __name__ == "__main__":
    sys.exit(main())
