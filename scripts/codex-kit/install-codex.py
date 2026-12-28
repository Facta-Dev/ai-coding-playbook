#!/usr/bin/env python3
"""Install or check native Codex workflows, user hooks and provider commands."""

import argparse
from datetime import datetime, timezone
from importlib import import_module
import json
import os
from pathlib import Path
import shlex
import shutil
import subprocess
import sys
import tempfile

workflow = import_module("workflow-codex")
HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
COMPONENTS = ("workflow", "launchers", "hooks")


def guarded(path):
    for parent in reversed(path.parents):
        if parent.is_symlink() or (parent.exists() and not parent.is_dir()):
            raise ValueError(f"Unsafe destination: {parent}")
    if path.is_symlink() or (path.exists() and not path.is_file()):
        raise ValueError(f"Unsafe destination: {path}")
    return path


def hook_files(codex, migrate, project=False):
    """Merge exact command groups, keeping unrelated handlers and metadata."""
    folder = codex / "hooks"
    path = guarded(codex / "hooks.json")
    files = {
        folder / "hook-codex.py": (HERE / "hooks/hook-codex.py").read_text(),
        folder / "codegraph_gate-codex.py": (ROOT / "kit/hooks/codegraph_gate.py").read_text(),
        folder / "knowledge-sync-codex.sh": (ROOT / "scripts/hooks/knowledge-sync.sh").read_text(),
    }
    def command(interpreter, filename):
        if project:
            return f'{interpreter} "$(git rev-parse --show-toplevel)/.codex/hooks/{filename}"'
        return f"{interpreter} {shlex.quote(str(folder / filename))}"

    driver = command("python3 -I", "hook-codex.py")
    gate = command("python3 -I", "codegraph_gate-codex.py")
    sync = command("bash", "knowledge-sync-codex.sh")
    spec = [
        ("PreToolUse", "^(Read|Bash)$", gate),
        ("PreToolUse", "^Bash$", driver),
        ("UserPromptSubmit", None, driver),
        ("PostToolUse", "^(apply_patch|Write|Edit)$", sync),
        ("Stop", None, sync),
        ("PostModelRequest", None, driver),
    ]
    old = path.read_text() if path.exists() else "{}"
    config = json.loads(old)
    hooks = config.setdefault("hooks", {})
    legacy = {
        ("PreToolUse", ("rtk", "hook", "claude")),
        ("PreToolUse", ("python3", str(folder / "codegraph_gate.py"))),
        ("UserPromptSubmit", ("codegraph", "prompt-hook")),
        ("PostToolUse", ("bash", str(folder / "knowledge-sync.sh"))),
        ("Stop", ("bash", str(folder / "knowledge-sync.sh"))),
        ("Stop", ("bash", str(folder / "cost-sync.sh"))),
    }
    if project:
        legacy.update({
            ("PostToolUse", ("bash", "$CLAUDE_PROJECT_DIR/scripts/hooks/knowledge-sync.sh")),
            ("Stop", ("bash", "$CLAUDE_PROJECT_DIR/scripts/hooks/knowledge-sync.sh")),
            ("Stop", ("bash", "$CLAUDE_PROJECT_DIR/scripts/hooks/cost-sync.sh")),
        })
    for event, groups in hooks.items():
        for group in groups[:]:
            for handler in group["hooks"][:]:
                handler_command = handler.get("command", "")
                if handler.get("type") == "command" and (event, tuple(shlex.split(handler_command))) in legacy:
                    if not migrate:
                        raise ValueError(f"Previous kit hook found in {path}. Review --migrate-hooks first.")
                    group["hooks"].remove(handler)
            if not group["hooks"]:
                groups.remove(group)
    for event, matcher, command in spec:
        group = {"hooks": [{"type": "command", "command": command, "timeout": 10}]}
        if matcher:
            group["matcher"] = matcher
        groups = hooks.setdefault(event, [])
        if group not in groups:
            if any(h.get("command") == command for g in groups for h in g["hooks"]):
                raise ValueError(f"Custom {event} hook preserved in {path}: {command}")
            groups.append(group)
    if config != json.loads(old):
        files[path] = json.dumps(config, indent=2, ensure_ascii=False) + "\n"
    return files


def plan(args):
    if args.user:
        root = (args.dest or Path.home()).absolute()
        codex = root / ".codex"
        if not args.dest and os.environ.get("CODEX_HOME"):
            codex = Path(os.environ["CODEX_HOME"]).expanduser().absolute()
    else:
        root = args.project.absolute()
        codex = root / ".codex"
        if not root.is_dir():
            raise ValueError(f"Project directory does not exist: {root}")
    components = args.only or (COMPONENTS if args.user else ("workflow",))
    files = {}
    executables = set()
    if "workflow" in components:
        files.update(workflow.render(root, codex, args.user, args.stack, args.stack_only))
    if "launchers" in components:
        bindir = (args.bin_dir or root / ".local/bin").absolute()
        for provider in ("ollama", "openai", "zai"):
            path = bindir / f"codex-{provider}"
            files[path] = (workflow.PORT / "bin" / f"{provider}-codex.sh").read_text()
            executables.add(path)
    if args.project_hooks:
        project_root = subprocess.run(["git", "-C", str(root), "rev-parse", "--show-toplevel"],
                                      text=True, capture_output=True, check=False)
        if project_root.returncode or Path(project_root.stdout.strip()).resolve() != root.resolve():
            raise ValueError("--project-hooks requires the root of a Git worktree")
    if "hooks" in components or args.project_hooks:
        files.update(hook_files(codex, args.migrate_hooks, args.project_hooks))
    return root, codex, files, executables


def install(args):
    root, codex, files, executables = plan(args)
    pending, previous, conflicts = {}, {}, []
    for path, content in files.items():
        guarded(path)
        if path.parent == codex / "agents":
            legacy = guarded(path.with_name(path.name.replace("-codex.toml", ".toml")))
            if legacy.exists():
                if args.upgrade_workflow:
                    previous[legacy] = None
                    print(f"retire {legacy} (backup)")
                else:
                    conflicts.append(str(legacy))
        if path.exists():
            before = path.read_bytes()
            if before == content.encode() and (path not in executables or os.access(path, os.X_OK)):
                continue
            if path != codex / "hooks.json" and not (
                args.upgrade_workflow and path not in executables and path.parent != codex / "hooks"
            ):
                conflicts.append(str(path))
                continue
            previous[path] = before
            print(f"update {path} (backup)")
        else:
            print(f"create {path}")
        pending[path] = content.encode()
    if conflicts:
        raise ValueError("Conflicting files (preserved):\n" + "\n".join(conflicts))
    if args.check or args.dry_run:
        return int(args.check and bool(pending or previous))
    if previous:
        stamp = datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%S.%fZ")
        backup = codex / "backups" / stamp
        for path in previous:
            rel = path.relative_to(codex) if path.is_relative_to(codex) else path.relative_to(root)
            target = guarded(backup / rel)
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(path, target)
        print(f"backup {backup}")
    for path, data in pending.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        if path in previous:
            if guarded(path).read_bytes() != previous[path]:
                raise ValueError(f"Concurrent change: {path}")
            with tempfile.NamedTemporaryFile(dir=path.parent, delete=False) as out:
                out.write(data)
            temporary = Path(out.name)
            try:
                shutil.copymode(path, temporary)
                os.replace(temporary, path)
            finally:
                temporary.unlink(missing_ok=True)
        else:
            with path.open("xb") as out:
                out.write(data)
        if path in executables:
            path.chmod(0o755)
    for path, before in previous.items():
        if before is None:
            if guarded(path).read_bytes() != (backup / path.relative_to(codex)).read_bytes():
                raise ValueError(f"Concurrent change: {path}")
            path.unlink()
    if codex / "hooks.json" in pending:
        print("Review the new hooks in /hooks, then start a new session.")
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    target = parser.add_mutually_exclusive_group(required=True)
    target.add_argument("project", nargs="?", type=Path, help="existing project directory")
    target.add_argument("--user", action="store_true", help="install the user kit and both providers")
    parser.add_argument("--dest", type=Path, help="isolated user home, ignoring CODEX_HOME")
    parser.add_argument("--bin-dir", type=Path, help="launcher directory (default HOME/.local/bin)")
    parser.add_argument("--only", choices=COMPONENTS, action="append", help="user components, repeatable")
    parser.add_argument("--migrate-hooks", action="store_true", help="replace known legacy hooks with backup")
    parser.add_argument("--project-hooks", action="store_true", help="install portable hooks at a Git root")
    parser.add_argument("--upgrade-workflow", action="store_true",
                        help="back up and replace conflicting workflow files and previous kit role names")
    parser.add_argument("--stack", choices=sorted(workflow.STACKS), help="add a stack's skills, rules and roles")
    parser.add_argument("--stack-only", action="store_true", help="use shared workflows from the user install")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--check", action="store_true", help="exit 1 on drift, without writing")
    mode.add_argument("--dry-run", action="store_true", help="preview without writing")
    args = parser.parse_args()
    if args.user and (args.stack or args.stack_only or args.project_hooks):
        parser.error("--stack and --project-hooks require a project directory")
    if args.stack_only and not args.stack:
        parser.error("--stack-only requires --stack")
    if not args.user and (args.dest or args.only or args.bin_dir):
        parser.error("--dest, --only and --bin-dir require --user")
    if args.migrate_hooks and not (args.user or args.project_hooks):
        parser.error("--migrate-hooks requires --user or --project-hooks")
    try:
        return install(args)
    except (OSError, ValueError, TypeError, KeyError, AttributeError) as error:
        sys.exit(f"Install failed: {error}")


if __name__ == "__main__":
    sys.exit(main())
