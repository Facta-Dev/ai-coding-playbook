#!/usr/bin/env python3
"""Exercise Codex CLI discovery over stdio, without sending a prompt to a model."""

import argparse
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
from threading import Timer

HERE = Path(__file__).resolve().parent


def probe(command, env, project, operations):
    with subprocess.Popen([command, "--no-daemon", "app-server"], cwd=project, env=env,
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True) as server:
        timer = Timer(45, server.kill)
        timer.start()

        def request(number, method, params):
            message = {"method": method, "params": params}
            if number:
                message["id"] = number
            server.stdin.write(json.dumps(message) + "\n")
            server.stdin.flush()
            if not number:
                return
            for line in server.stdout:
                response = json.loads(line)
                if response.get("id") == number:
                    if "error" in response:
                        raise ValueError(f"{method}: {response['error']}")
                    return response["result"]
            raise RuntimeError(f"{command} closed during {method} (status {server.poll()})")

        try:
            request(1, "initialize", {"clientInfo": {"name": "playbook-check", "version": "1"}})
            request(None, "initialized", {})
            return [request(i, method, params) for i, (method, params) in enumerate(operations, 2)]
        finally:
            server.stdin.close()
            try:
                server.wait(timeout=5)
            except subprocess.TimeoutExpired:
                server.kill()
                server.wait()
            timer.cancel()


def inspect_hooks(project):
    result, = probe("codex", os.environ, project, [("hooks/list", {"cwds": [str(project)]})])
    bad = 0
    for item in result["data"]:
        for issue in item["errors"]:
            print(issue["message"], file=sys.stderr)
            bad += 1
        for hook in item["hooks"]:
            trust = hook["trustStatus"]
            print(hook["source"], hook["eventName"], trust, hook.get("pluginId") or "")
            bad += trust not in {"trusted", "managed"}
    if bad:
        print(f"Review {bad} hook issues in /hooks.")
    return int(bool(bad))


def smoke(home):
    codex = home / ".codex"
    project = home / "sample project"
    project.mkdir()
    env = {"HOME": str(home), "CODEX_HOME": str(codex),
           "PATH": str(home / ".local/bin") + os.pathsep + os.environ["PATH"]}
    installer = [sys.executable, str(HERE / "install-codex.py")]
    subprocess.run([*installer, "--user", "--dest", str(home)], check=True, stdout=subprocess.DEVNULL)
    subprocess.run([*installer, str(project), "--stack", "golang", "--stack-only"],
                   check=True, stdout=subprocess.DEVNULL)
    subprocess.run(["git", "init", "-q"], cwd=project, env=env, check=True)
    expected = {p.parent.name for base in [home, project] for p in base.glob(".agents/skills/*/SKILL.md")}
    cwd = str(project)
    for provider, other in (("ollama", "openai"), ("openai", "ollama")):
        launcher = f"codex-{provider}"
        (codex / "config.toml").write_text(
            f'model_provider = "{other}"\n[projects.{json.dumps(cwd)}]\ntrust_level = "trusted"\n')
        config, skills, hooks = probe(launcher, env, project, [
            ("config/read", {"cwd": cwd}),
            ("skills/list", {"cwds": [cwd], "forceReload": True}),
            ("hooks/list", {"cwds": [cwd]})])
        actual = config["config"]["model_provider"]
        if actual != provider:
            raise ValueError(f"{launcher} selected {actual}")
        if provider == "ollama" and config["config"]["model"] != "glm-5.3-flash:cloud":
            raise ValueError("Incorrect Ollama workhorse")
        skill_set = skills["data"][0]
        hook_set = hooks["data"][0]
        for item in (skill_set, hook_set):
            if item["errors"]:
                raise ValueError(item["errors"])
        found = {s["name"] for s in skill_set["skills"] if s["enabled"]}
        if expected - found:
            raise ValueError(f"Undiscovered skills: {sorted(expected - found)}")
        events = sorted(h["eventName"] for h in hook_set["hooks"] if h["source"] == "user")
        if events != sorted(["preToolUse", "preToolUse", "postToolUse", "postModelRequest",
                             "stop", "userPromptSubmit"]):
            raise ValueError(f"Unexpected hook registrations: {events}")
        print(f"{launcher}: provider {actual}, {len(expected)} kit skills, {len(events)} user hooks")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--hooks", type=Path, help="inspect actual hook trust for this project")
    args = parser.parse_args()
    if args.hooks:
        sys.exit(inspect_hooks(args.hooks.resolve()))
    with tempfile.TemporaryDirectory() as directory:
        smoke(Path(directory))
