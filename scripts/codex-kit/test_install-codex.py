"""Exercise the operator-facing Codex kit installer in disposable projects."""

from importlib import import_module
import json
import os
import subprocess
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path

workflow = import_module("workflow-codex")
plugins = import_module("install-plugins-codex")
INSTALL = Path(__file__).with_name("install-codex.py")
SKILLS = {"spec-new", "spec-clarify", "spec-plan", "spec-tasks", "tdd-cycle",
          "spec-verify", "recon", "blueprint", "retro", "kit-audit"}


class InstallTest(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.repo = Path(temp.name) / "sample project"
        self.repo.mkdir()

    def install(self, *flags, expected=0):
        target = ["--dest", str(self.repo)] if "--user" in flags else [str(self.repo)]
        result = subprocess.run([sys.executable, str(INSTALL), *target, *flags],
                                capture_output=True, text=True, check=False)
        self.assertEqual(result.returncode, expected, result.stderr)
        return result.stdout + result.stderr

    def test_portable_workflow(self):
        (self.repo / "CLAUDE.md").write_text("Run make verify.")
        self.install("--dry-run")
        self.install("--check", expected=1)
        self.assertEqual(list(self.repo.iterdir()), [self.repo / "CLAUDE.md"])
        self.install()
        self.install("--check")
        self.install()
        self.assertIn("CLAUDE.md", (self.repo / "AGENTS.md").read_text())
        skills = self.repo / ".agents/skills"
        self.assertEqual({d.name for d in skills.iterdir()}, SKILLS)
        for name in SKILLS:
            body = (skills / name / "SKILL.md").read_text()
            self.assertIn(f"name: {name}\n", body)
            self.assertNotIn("~/.claude", body)
            self.assertNotIn("`/spec-", body)
        for name, template in [("spec-new", "spec"), ("spec-plan", "plan"), ("spec-tasks", "tasks")]:
            relative = f"assets/{template}-codex.md"
            self.assertIn(relative, (skills / name / "SKILL.md").read_text())
            self.assertTrue((skills / name / relative).is_file())
        for name in ("spec-new", "spec-clarify", "spec-plan", "spec-tasks"):
            self.assertIn("allow_implicit_invocation: false",
                          (skills / name / "agents/openai.yaml").read_text())
        agents = list((self.repo / ".codex/agents").glob("*.toml"))
        self.assertEqual(len(agents), 7)
        for path in agents:
            name = path.stem.removesuffix("-codex")
            agent = tomllib.loads(path.read_text())
            self.assertEqual(agent["name"], name)
            self.assertTrue(agent["developer_instructions"])
            self.assertNotIn("model", agent)
        self.assertFalse((self.repo / ".claude").exists())

    def test_provider_launchers(self):
        flags = ("--user", "--only", "launchers")
        self.install(*flags, "--dry-run")
        self.assertEqual(list(self.repo.iterdir()), [])
        self.install(*flags)
        self.install(*flags, "--check")
        self.assertFalse((self.repo / ".codex").exists())
        bin_dir = self.repo / ".local/bin"
        self.assertEqual({p.name for p in bin_dir.iterdir()},
                         {"codex-ollama", "codex-openai", "codex-zai"})
        stub = bin_dir / "codex"
        stub.write_text('#!/bin/sh\nprintf "%s\\n" "$@"\nexit 17\n')
        stub.chmod(0o755)
        for provider, model in (("openai", None), ("ollama", "glm-5.3-flash:cloud"),
                                ("openai", "custom-model"), ("ollama", "other:cloud"),
                                ("zai", "glm-5.4"), ("zai", "glm-5.4-v")):
            env = {"PATH": f"{bin_dir}:{os.environ['PATH']}"}
            if model:
                env[f"CODEX_{provider.upper()}_MODEL"] = model
            args = ["exec", "--ephemeral", "a prompt with $variables, 'quotes' and spaces"]
            env["ZAI_API_KEY"] = env.get("ZAI_API_KEY", "test-key")
            result = subprocess.run([f"codex-{provider}", *args], text=True, env=env, capture_output=True)
            self.assertEqual(result.returncode, 17, result.stderr)
            expected = ["-c", f'model_provider="{provider}"']
            if provider == "zai":
                expected.extend([
                    "-c", 'model_providers.zai.name="Z.AI GLM Coding Plan"',
                    "-c", 'model_providers.zai.base_url="https://api.z.ai/api/v1"',
                    "-c", 'model_providers.zai.env_key="ZAI_API_KEY"',
                    "-c", 'model_providers.zai.wire_api="responses"',
                ])
            if model or provider == "zai":
                expected.extend(["-c", f"model={model}"])
            self.assertEqual(result.stdout.splitlines(), expected + args)

    def test_merge_and_migrate_user_hooks(self):
        config = self.repo / ".codex/hooks.json"
        config.parent.mkdir()
        own = {"hooks": [{"type": "command", "command": "custom-status"}]}
        legacy = {"matcher": "Bash", "hooks": [{"type": "command", "command": "rtk hook claude"}]}
        old = json.dumps({"hooks": {"PreToolUse": [own, legacy]}})
        config.write_text(old)
        flags = ("--user", "--only", "hooks")
        self.install(*flags, expected=1)
        self.assertEqual(config.read_text(), old)
        self.install(*flags, "--migrate-hooks")
        self.install(*flags, "--check")
        self.install(*flags)
        hooks = json.loads(config.read_text())["hooks"]
        self.assertIn(own, hooks["PreToolUse"])
        self.assertNotIn(legacy, hooks["PreToolUse"])
        self.assertEqual(len(hooks["PostModelRequest"]), 1)
        backups = list(config.parent.glob("backups/**/hooks.json"))
        self.assertEqual([p.read_text() for p in backups], [old])

    def test_portable_project_hooks_from_a_subdirectory(self):
        subprocess.run(["git", "init", "-q"], cwd=self.repo, check=True)
        flags = ("--project-hooks",)
        self.install(*flags)
        self.install(*flags, "--check")
        config = (self.repo / ".codex/hooks.json").read_text()
        self.assertNotIn(str(self.repo), config)
        self.assertNotIn("CLAUDE_PROJECT_DIR", config)
        directory = self.repo / "nested"
        directory.mkdir()
        groups = json.loads(config)["hooks"]
        self.assertIn("PostModelRequest", groups)
        for name, handlers in groups.items():
            for group in handlers:
                command = group["hooks"][0]["command"]
                result = subprocess.run(["bash", "-c", command], cwd=directory,
                                        text=True, input=json.dumps({"hook_event_name": name}),
                                        capture_output=True)
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertEqual(result.stdout, "")

    def test_project_hook_migration_and_safety(self):
        subprocess.run(["git", "init", "-q"], cwd=self.repo, check=True)
        config = self.repo / ".codex/hooks.json"
        config.parent.mkdir()
        sync = 'bash "$CLAUDE_PROJECT_DIR/scripts/hooks/knowledge-sync.sh"'
        config.write_text(json.dumps({"hooks": {"Stop": [{"hooks": [
            {"type": "command", "command": sync},
            {"type": "command", "command": "local-event-logger"}]}]}}))
        self.install("--project-hooks", expected=1)
        self.install("--project-hooks", "--migrate-hooks")
        self.assertNotIn("CLAUDE_PROJECT_DIR", config.read_text())
        self.assertIn("local-event-logger", config.read_text())

    def test_aggregate_tokens_and_translate_rtk(self):
        self.install("--user")
        self.install("--user", "--check")
        hook = self.repo / ".codex/hooks/hook-codex.py"
        def run(event):
            output = subprocess.check_output([sys.executable, str(hook)], input=json.dumps(event),
                                             text=True, cwd=self.repo, env=env)
            return json.loads(output or "{}")
        env = {"PATH": f"{self.repo}:{os.environ['PATH']}", "HOME": str(self.repo)}
        rtk = self.repo / "rtk"
        rtk.write_text("""#!/bin/sh
echo '{"hookSpecificOutput":{"hookEventName":"PreToolUse","updatedInput":{"command":"rtk git status"}}}'
""")
        rtk.chmod(0o755)
        event = {"hook_event_name": "PreToolUse", "tool_name": "Bash", "tool_input": {"command": "git status"}}
        self.assertEqual(run(event)["hookSpecificOutput"], {
            "hookEventName": "PreToolUse", "permissionDecision": "allow",
            "updatedInput": {"command": "rtk git status"}})
        subprocess.run(["git", "init", "-q"], cwd=self.repo, check=True)
        event = {"hook_event_name": "PostModelRequest", "status": "completed",
                 "cwd": str(self.repo), "model": "probe", "token_usage": {
                     "input_tokens": 12, "cached_input_tokens": 5, "output_tokens": 3,
                     "reasoning_output_tokens": 2, "total_tokens": 15}}
        for status in ("completed", "failed", "cancelled", "completed"):
            run(dict(event, status=status))
        costs = json.loads((self.repo / ".codex/costs-codex.json").read_text())
        self.assertEqual(costs["models"]["probe"]["total_tokens"], 30)

    def test_keep_guidance_and_preflight_conflicts(self):
        guidance = self.repo / "AGENTS.md"
        guidance.write_text("My build command")
        conflict = self.repo / ".agents/skills/tdd-cycle/SKILL.md"
        conflict.parent.mkdir(parents=True)
        conflict.write_text("My skill")
        self.assertIn(str(conflict.relative_to(self.repo)), self.install(expected=1))
        self.assertEqual(conflict.read_text(), "My skill")
        self.assertFalse((self.repo / ".codex").exists())
        conflict.unlink()
        self.install()
        self.assertEqual(guidance.read_text(), "My build command")
        conflict.write_text("My updated skill")
        self.install("--check", expected=1)
        self.install("--dry-run", expected=1)
        self.assertEqual(conflict.read_text(), "My updated skill")

    def test_refuse_redirected_destination(self):
        outside = self.repo.parent / "outside"
        outside.mkdir()
        (self.repo / ".agents").symlink_to(outside, target_is_directory=True)
        self.install(expected=1)
        self.assertEqual(list(outside.iterdir()), [])

    def test_all_stack_commands_roles_and_credits(self):
        self.assertEqual(len(workflow.STACKS), 16)
        root = self.repo / 'Project "quoted"'
        for stack in workflow.STACKS:
            with self.subTest(stack=stack):
                inputs = workflow.ROOT / stack / ".claude"
                plan = workflow.render(root, root / ".codex", stack=stack, stack_only=True)
                commands = {p.stem for p in (inputs / "commands").glob("*.md")}
                rendered = {p.parent.name for p in plan if p.name == "SKILL.md"}
                self.assertEqual(rendered, commands | {"playbooks"})
                self.assertEqual(sum(p.name == "CREDITS-codex.md" for p in plan),
                                 len(list(inputs.glob("skills/*/CREDITS.md"))))
                roles = {p.stem for p in (inputs / "agents").rglob("*.md")}
                config = [tomllib.loads(body) for p, body in plan.items() if p.suffix == ".toml"]
                self.assertEqual({role["name"] for role in config}, roles)
                self.assertTrue(all(c["description"] and c["developer_instructions"] for c in config))
                for p in plan:
                    if p.name == "SKILL.md" or p.suffix == ".toml":
                        self.assertNotIn("<app>", plan[p])
                        self.assertNotIn("<APP>", plan[p])
                        self.assertNotIn(".claude/", plan[p])

    def test_stack_has_an_offline_catalog(self):
        flags = ("--stack", "frontend", "--stack-only")
        self.install(*flags)
        self.install(*flags, "--check")
        skill = self.repo / ".agents/skills/playbooks"
        self.assertIn("references/codex/README-codex.md", (skill / "SKILL.md").read_text())
        assets = skill / "references"
        catalog = json.loads((assets / "manifest-codex.json").read_text())
        self.assertEqual(len(catalog["playbooks"]), len(list(workflow.ROOT.glob("PLAYBOOK_*.md"))))
        for book in catalog["playbooks"]:
            self.assertTrue((assets / book["file"]).is_file())
        self.assertFalse((self.repo / ".agents/skills/blueprint").exists())

    def test_workflow_upgrade_keeps_the_original(self):
        old = self.repo / ".codex/agents/advisor.toml"
        old.parent.mkdir(parents=True)
        old.write_text('name = "advisor"\n')
        self.install(expected=1)
        self.install("--upgrade-workflow", "--dry-run")
        self.assertTrue(old.exists())
        self.install("--upgrade-workflow")
        self.install("--check")
        self.assertFalse(old.exists())
        self.assertTrue(old.with_name("advisor-codex.toml").is_file())
        copies = list((self.repo / ".codex/backups").glob("*/agents/advisor.toml"))
        self.assertEqual([p.read_text() for p in copies], ['name = "advisor"\n'])

    def test_detached_kit_check(self):
        self.install("--user", "--only", "workflow")
        validator = self.repo / ".codex/scripts/kit_check-codex.py"
        env = {"HOME": str(self.repo), "PATH": os.environ["PATH"]}
        def report(expected):
            proc = subprocess.run([sys.executable, str(validator), "--json"], cwd=self.repo,
                                  capture_output=True, text=True, env=env)
            self.assertEqual(proc.returncode, expected, proc.stderr)
            return json.loads(proc.stdout)
        self.assertFalse(report(0)["errors"])
        (self.repo / ".codex/agents/advisor-codex.toml").write_text("missing =")
        (self.repo / ".agents/skills/spec-new/assets/spec-codex.md").unlink()
        failures = str(report(1)["errors"])
        self.assertIn("advisor-codex.toml", failures)
        self.assertIn("spec-codex.md", failures)

    def test_native_blueprint_validator(self):
        self.install()
        linter = self.repo / ".agents/skills/blueprint/scripts/blueprint-lint-codex.py"
        bundle = self.repo / "bundle"
        workspace = bundle / "workspace"
        workspace.mkdir(parents=True)
        (workspace / "AGENTS.md").write_text("Build and test")
        (bundle / "blueprint.md").write_text("Missing sections")
        def lint(*args):
            result = subprocess.run([sys.executable, str(linter), "--json", str(bundle), *args],
                                    capture_output=True, text=True)
            self.assertEqual(result.returncode, 2)
            return json.loads(result.stdout)["errors"]
        self.assertIn("CLAUDE.md", str(lint()))
        codex_errors = str(lint("--codex"))
        self.assertNotIn("CLAUDE.md", codex_errors)
        self.assertIn("missing numbered sections", codex_errors)
        (workspace / "AGENTS.md").unlink()
        self.assertIn("AGENTS.md", str(lint("--codex")))

    def test_plugin_catalog_and_offline_preview(self):
        ids = [plugin for *_, items in plugins.catalog() for plugin in items]
        self.assertEqual(len(ids), len(set(ids)))
        self.assertEqual(len([p for p in ids if "@beautiful-" in p]), 21)
        self.assertIn("beautiful-article-skills@garden-skills", ids)
        self.assertIn("understand-anything@understand-anything", ids)
        self.assertIn("ecc@ecc", ids)
        result = subprocess.run([sys.executable, str(INSTALL.with_name("install-plugins-codex.py")),
                                 "--local", "--dir", str(self.repo), "--dry-run",
                                 "--only", "beautiful-reactnative"],
                                text=True, capture_output=True, check=True, env={"PATH": ""})
        self.assertIn("beautiful-react-native", result.stdout)
        self.assertIn("beautiful-reactnative@beautiful-reactnative", result.stdout)

    def test_unsafe_backup_is_rejected_before_writing(self):
        folder = self.repo / ".codex"
        folder.mkdir()
        config = folder / "hooks.json"
        config.write_text('{"hooks":{}}')
        (folder / "backups").symlink_to(self.repo.parent, target_is_directory=True)
        self.install("--user", "--only", "hooks", expected=1)
        self.assertEqual(config.read_text(), '{"hooks":{}}')
        self.assertFalse((folder / "hooks").exists())


class WrapperDryRunTest(unittest.TestCase):
    """Wrapper dry-runs must only plan: exit 0 and nothing created in the sandbox home.

    Mirrors the install-user-kit.sh AC-007 / AC-011 shape for the Codex wrappers.
    The prereqs wrapper is the regression case: its CLI version probe used to run
    the CLI for real (codex unpacks sandbox dirs into the home) even under --dry-run.
    """

    HERE = Path(__file__).resolve().parent

    def dry_run(self, *argv):
        """Run one wrapper with HOME pointed at an empty sandbox; return (result, home, repo)."""
        home_temp = tempfile.TemporaryDirectory()
        self.addCleanup(home_temp.cleanup)
        repo_temp = tempfile.TemporaryDirectory()
        self.addCleanup(repo_temp.cleanup)
        home = Path(home_temp.name) / "home"
        home.mkdir()
        repo = Path(repo_temp.name) / "repo"
        repo.mkdir()
        subprocess.run(["git", "init", "-q"], cwd=repo, check=True)
        argv = [str(arg).replace("{repo}", str(repo)) for arg in argv]
        result = subprocess.run(argv, cwd=str(repo), text=True, capture_output=True,
                                env={"HOME": str(home), "PATH": os.environ["PATH"]})
        return result, home, repo

    def home_is_untouched(self, home):
        self.assertEqual(list(home.iterdir()), [], list(home.iterdir()))

    def test_bootstrap_dry_run_is_zero_side_effect(self):
        result, home, repo = self.dry_run(str(self.HERE / "bootstrap-codex.sh"), "--dry-run")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.home_is_untouched(home)

    def test_configure_repo_dry_run_is_zero_side_effect(self):
        result, home, repo = self.dry_run(str(self.HERE / "configure-repo-codex.sh"),
                                          "{repo}", "--dry-run")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.home_is_untouched(home)
        self.assertEqual(list(repo.iterdir()), [repo / ".git"])

    def test_install_ai_tools_dry_run_is_zero_side_effect(self):
        result, home, repo = self.dry_run(sys.executable,
                                          str(self.HERE / "install-ai-tools-codex.py"), "--dry-run")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.home_is_untouched(home)

    def test_install_prereqs_dry_run_is_zero_side_effect(self):
        result, home, repo = self.dry_run(str(self.HERE / "install-prereqs-codex.sh"), "--dry-run")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.home_is_untouched(home)


if __name__ == "__main__":
    unittest.main()
