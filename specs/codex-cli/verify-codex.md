# Verification · 2026-12-27

| Criterion | Check | Result |
| --- | --- | --- |
| AC-1 | Codex CLI 0.179.0 in a disposable Git repository and home. Call app-server `skills/list` for the project and inspect the client tool schema with a loopback-only capture. | Seven enabled repository skills, zero discovery errors. Both advisor and code-scout appear in the tool schema. |
| AC-1 | `codex debug prompt-input` from the installed project | The new project instructions appear in the session input. |
| AC-2 | `python3 scripts/codex-kit/test_install.py` | Template links resolve inside the installed skills. Tests parse both agent TOMLs, check model inheritance and check explicit invocation policy. |
| AC-3 | Same installer tests | Preview and check leave the target untouched. Repeat installation succeeds. Differing files and redirected directories fail before writes. Existing project guidance is preserved. |

The initial test run failed with the installer entry point absent. All three
tests passed after implementation. Runtime checks inspected discovery locally.
The configured review provider returned HTTP 429 before it could review the
change. The repository-wide playbook lint also reports 15 manifest errors for
five pre-existing untracked UI playbooks. The playbook mirror check reports
16 existing differences in the CLAUDE_CODE copies.
