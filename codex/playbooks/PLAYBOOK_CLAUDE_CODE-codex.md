---
id: CLAUDE_CODE
version: 1.0.0
status: active
last_reviewed: 2026-12-27
review_cadence_days: 60
owner: engineering-productivity
depends_on: [MASTER]
---

# Codex CLI operating guide

This edition uses the shared catalog identifier `CLAUDE_CODE` so dependencies
continue to resolve in both editions. See [installation](PLAYBOOK_INSTALL-codex.md),
[workflow and hooks](PLAYBOOK_CLAUDE_CODE_PART2-codex.md) and
[verification and operations](PLAYBOOK_CLAUDE_CODE_PART3-codex.md).

## 1. Responsibilities

| Area | Source of truth | How to verify |
| --- | --- | --- |
| Project instructions | `AGENTS.md` in the target repository | Compare the named commands to the build system |
| Persistent context | Specs, decisions, CodeGraph, Graphify | Query a symbol and follow a cross-module dependency |
| Workflows | `.agents/skills/<name>/SKILL.md` | Inspect `/skills` |
| Delegation | `.codex/agents/<role>-codex.toml` | Request one named role with a bounded question |
| Execution policy | Codex sandbox, approvals and `/hooks` | Review each command and its trust state |
| Coordination | Spec ownership, task evidence and Git worktrees | Inspect the diff and active claims before editing |
| Learning | `$retro` and `$kit-audit` | Reproduce, propose, review and verify the change |

## 2. Principles

Use the smallest relevant instruction set. State the goal, boundaries and
observable completion criteria before editing. Keep credentials out of prompts,
indexes and evidence. Preserve project-specific commands and local changes.
Give the reviewer the requirement and the actual diff. Run the project's
verification commands from a clean, reproducible working directory.

## 3. Directory structure

```text
~/.local/bin/
  codex-ollama
  codex-openai
~/.agents/skills/<name>/
  SKILL.md
  agents/openai.yaml             # explicit-only skills
  assets/                        # templates when needed
~/.codex/
  AGENTS.md
  config.toml                    # owned by the operator
  agents/<role>-codex.toml
  hooks.json
  hooks/
  rules/
  backups/
<project>/
  AGENTS.md
  .agents/skills/
  .codex/agents/
  .codex/rules/
  specs/<slug>/
```

Use the actual `CODEX_HOME` for the user configuration if customized. User
skills remain under `~/.agents/skills/`. A standalone project can carry all
the shared workflows. With the user kit present, use `--stack-only` to add
just the project's stack skills, roles and routing. Keep required runtime
filenames such as `SKILL.md` exactly as shown.

## 4. Instructions

Start with the build, test, lint and local service commands. State the working
language once. Document module boundaries, the tests that prove them and the
locations of accepted decisions. Keep stack-specific rules close to the code.
Use nested `AGENTS.md` for directory-specific instructions. The generated
`.codex/rules/` files are references loaded through `$playbooks` or an explicit
instruction. They do not register themselves as native policy.

## 5. Memory and indexes

Read the spec and the matching routing entry in the [manifest](../../manifest-codex.json).
For a multi-file question, use `$recon` with the project root and one question.
Run `codegraph explore <symbol> -p .` or `codegraph impact <symbol> -p .`
to find code, callers and affected files. Run `graphify query "<question>"`
for relationships, then confirm conclusions in the source. Use direct reads
for files outside the graph. Refresh both indexes after a branch change.
Keep learned facts small, durable, independently verifiable and free of credentials.

## 6. Agents and skills

### 6.1 Provider selection

Start a session with `codex-ollama` or `codex-openai`. Both use the same
installed assets and inherit the normal approval policy. See the
[provider runbook](../../CLAUDE_CODE_ROUTING_MODELS_OLLAMA-codex.md).

### 6.2 Skill discovery

Use `/skills` or type `$` to select a workflow. A skill with
`allow_implicit_invocation: false` must be invoked explicitly. The installer
keeps local templates beside the corresponding skill.

### 6.3 Shared agents

| Role | Input | Expected result |
| --- | --- | --- |
| `advisor` | Plan, repeated error or completion evidence | Risk, decision and missing proof |
| `code-scout` | One question and project root | Short, cited index findings |
| `blueprint-validator` | Blueprint and bundle | Blocking findings and a verdict |
| `stack-researcher` | Candidate dependencies | Verified versions, sources and dates |
| `kit-curator` | Kit change and drift report | Reversible proposal |
| `playbook-curator` | Catalog, source changes and lint | Consistency and maintenance findings |
| `playbook-reviewer` | Requirement and diff | Findings linked to governing sections |

### 6.4 Plugins

Manage plugins through `codex plugin`. Check the enabled ID before invoking
a namespaced skill such as `$beautiful-python:python-review`. A plugin may
supply skills, an MCP server, an LSP or hooks. Test each capability you use.
A successful installation only establishes registration and enabled status.

### 6.5 Shared workflows

Use `$spec-new`, `$spec-clarify`, `$spec-plan`, `$spec-tasks`, `$tdd-cycle`
and `$spec-verify` for feature delivery. `$blueprint` designs or audits a
system. `$recon` maps code. `$retro` reviews lessons and `$kit-audit` checks
the installed environment. Add stack workflows through `--stack`.
