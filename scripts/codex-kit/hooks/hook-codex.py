#!/usr/bin/env python3
"""Translate optional tool output to Codex's hook protocol and count reported usage."""

import fcntl
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile


def invoke(command, event):
    result = subprocess.run(command, input=json.dumps(event), text=True, capture_output=True,
                            timeout=4, check=True)
    return json.loads(result.stdout or "{}").get("hookSpecificOutput", {})


def rewrite(event):
    if event.get("tool_name") != "Bash":
        return
    original = event.get("tool_input", {}).get("command")
    if not original:
        return
    # RTK implements this input format even on systems without Claude installed.
    output = invoke(["rtk", "hook", "claude"], event)
    if output.get("permissionDecision") not in (None, "allow"):
        return
    command = output.get("updatedInput", {}).get("command")
    if (output.get("hookEventName") == "PreToolUse" and isinstance(command, str)
            and command.strip() and command != original):
        return {"hookEventName": "PreToolUse", "permissionDecision": "allow",
                "updatedInput": {"command": command}}


def record(event):
    usage = event.get("token_usage")
    model = event.get("model")
    if (event.get("status") != "completed" or not isinstance(usage, dict)
            or not isinstance(model, str) or not model or not event.get("cwd")):
        return
    keys = ("input_tokens", "cached_input_tokens", "output_tokens",
            "reasoning_output_tokens", "total_tokens")
    counts = {k: usage[k] for k in keys if type(usage.get(k)) is int and usage[k] >= 0}
    if not counts:
        return
    # Cached input and reasoning output are subsets, never additional tokens.
    counts.setdefault("total_tokens", counts.get("input_tokens", 0) + counts.get("output_tokens", 0))
    root = subprocess.check_output(["git", "-C", event["cwd"], "rev-parse", "--show-toplevel"],
                                   text=True, stderr=subprocess.DEVNULL, timeout=2).strip()
    folder = Path(root) / ".codex"
    if not root or folder.is_symlink():
        return
    folder.mkdir(exist_ok=True)
    path = folder / "costs-codex.json"
    lock = folder / ".costs-codex.lock"
    with os.fdopen(os.open(lock, os.O_CREAT | os.O_RDWR | os.O_NOFOLLOW, 0o600), "r+") as handle:
        fcntl.flock(handle, fcntl.LOCK_EX)
        if path.is_symlink() or (path.exists() and not path.is_file()):
            return
        data = json.loads(path.read_text()) if path.exists() else {"models": {}}
        totals = data["models"].setdefault(model, {})
        for key, count in counts.items():
            totals[key] = totals.get(key, 0) + count
        with tempfile.NamedTemporaryFile(dir=folder, prefix=".costs-codex.", delete=False) as out:
            out.write((json.dumps(data, indent=2, sort_keys=True) + "\n").encode())
        try:
            os.replace(out.name, path)
        finally:
            Path(out.name).unlink(missing_ok=True)


def dispatch(event):
    name = event.get("hook_event_name")
    if name == "PreToolUse":
        return rewrite(event)
    if name == "PostModelRequest":
        record(event)
    if name == "UserPromptSubmit":
        output = invoke(["codegraph", "prompt-hook"], event)
        context = output.get("additionalContext")
        if isinstance(context, str) and context.strip():
            return {"hookEventName": name, "additionalContext": context}


if __name__ == "__main__":
    try:
        reply = dispatch(json.load(sys.stdin))
        if reply:
            print(json.dumps({"hookSpecificOutput": reply}))
    except (OSError, ValueError, KeyError, TypeError, AttributeError, subprocess.SubprocessError):
        # Missing optional tools, malformed input or an unavailable counter must not block a turn.
        pass
