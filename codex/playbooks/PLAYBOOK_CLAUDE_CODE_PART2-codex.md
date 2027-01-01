---
id: CLAUDE_CODE_PART2
version: 1.0.0
status: active
last_reviewed: 2026-12-27
review_cadence_days: 60
owner: engineering-productivity
depends_on: [CLAUDE_CODE]
---

# Codex CLI workflow and controls

[Kit structure](PLAYBOOK_CLAUDE_CODE-codex.md) · [Operations](PLAYBOOK_CLAUDE_CODE_PART3-codex.md)

## 7. Execution controls

### 7.1 Ownership

The operator owns policy, provider settings, approvals, hooks and marketplace
trust. Keep a record of the approved command, executable path and expected
output. Review the scripts that a command launches, including its dependencies.

### 7.2 Activation

Run `python3 scripts/codex-kit/verify-codex.py --hooks .` from the checkout.
Review `modified` and `untrusted` entries in `/hooks`. Codex skips them until
approved. Review plugin updates separately. Reopen the session after changes.

### 7.3 Hook contracts

| Event | Action | Expected behavior |
| --- | --- | --- |
| `PreToolUse` | Route indexed reads and symbol searches through CodeGraph | One redirection per session and symbol. An unavailable index leaves the call alone |
| `PreToolUse` for Bash | Request an RTK rewrite | Return `permissionDecision: allow` with a valid changed command, or no output |
| `UserPromptSubmit` | Ask CodeGraph for structural context | Return only its additional context when available |
| `PostToolUse` after editing | Refresh existing indexes | Queue a debounced background job |
| `Stop` | Catch edits performed through shell commands | Use the same repository lock |
| `PostModelRequest` | Count reported tokens | Accumulate completed attempts per model in `.codex/costs-codex.json` |

The project hook in the playbook checkout resolves the Git root from the
current directory. User sync hooks and the checkout share the same debounce
lock. Never initialize a new index as a side effect of a hook. Use the index
command in the [installation playbook](PLAYBOOK_INSTALL-codex.md).

## 8. Parallel sessions

Use one scoped task and worktree per owner. Reserve shared schemas, lockfiles,
generated outputs and migration sequence numbers before splitting work. Check
the owner and current diff on resumption. Record integration order in the spec.
Re-read files after a parallel edit. Resolve changes in the owning worktree,
then re-run integration checks on the combined result.

## 9. Spec-driven delivery

| Skill | Required input | Result |
| --- | --- | --- |
| `$spec-new` | Bounded problem and user | Draft with stable requirements and observable acceptance criteria |
| `$spec-clarify` | Draft, constraints and unresolved decisions | Clarified scope with explicit assumptions |
| `$spec-plan` | Clarified spec and routed playbooks | Design, dependencies, risks, test strategy and rollback |
| `$spec-tasks` | Accepted plan | Ordered tasks mapped to acceptance criteria |
| `$tdd-cycle` | One task and its verifier | Red, green and regression evidence |
| `$spec-verify` | Actual changes and test outcomes | Evidence per criterion and outstanding issues |

Keep a single spec directory per feature. Use the project templates first and
the bundled assets otherwise. Transition from draft to clarified, planned,
in-progress, verified and closed. A superseding decision must name the earlier
spec. Verify authorization, tenancy, data retention, failure modes and rollback
where they apply.

## 10. Test-driven delivery

Start with a failing observable example. Check that the failure identifies
the missing behavior. Implement the smallest change that satisfies it, run
the focused suite, then refactor under a green suite. For a protocol change,
include missing fields, malformed input and a real consumer. For installation
code, include existing files, untrusted paths and a repeat run.

## 11. Discovery

Use `/skills` for workflow names, `/plugins` for installed integrations,
`/mcp` for servers and `/hooks` for lifecycle commands. Resolve a missing
workflow by checking its scope, `SKILL.md` frontmatter and invocation policy.
Keep one active definition of each agent name per scope.

## 12. Providers and per-run overrides

```bash
codex-ollama -C /path/to/project
codex-openai -C /path/to/project
CODEX_OLLAMA_MODEL=my-installed-model codex-ollama
CODEX_OPENAI_MODEL=my-enabled-model codex-openai
```

Bare `codex` keeps the operator's defaults. Use one provider for a session.
Do not pass conflicting provider flags. Check model availability before
assigning an expensive or long-running workflow.

## 13. Learning

Run `$retro` after a delivery cycle. Keep one durable fact per note. Move
repeated decisions to project instructions, reusable procedures to skills and
deterministic checks to tests. Review proposed kit changes with `kit-curator`.
Keep prompts, credentials and raw tool output out of the token ledger.

## 14. Governance

Limit each integration to the files and capabilities it needs. Preserve
existing configuration, disabled plugins and unrelated hooks. Preview a
migration, review the affected paths, back up prior contents and verify before
using a new role or hook. Use a separate profile for experiments.
