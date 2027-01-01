# ai-coding-playbook - Architecture Diagrams

Rendered with [Archify](https://github.com/tt-a1i/archify). Each entry is a standalone,
explorable HTML page (inline SVG, dark/light themes, live motion) paired with its source
JSON candidate and an SVG export. The set documents this repository's operating contract:
the playbook catalog and its per-kit copies, the `kit/` user-scope layer (agents, skills,
rules, hooks, settings fragments) installed into `~/.claude`, the `scripts/claude-kit/`
install layer driven by the bootstrap decision tree, and the async hooks that keep the
knowledge indexes fresh and bill every session.

| Diagram | Type | What it shows | JSON | HTML | SVG |
|---|---|---|---|---|---|
| c4-containers | architecture | Container view: the `PLAYBOOK_*.md` playbook contracts as the normative source, the `kit/` user-scope layer and the `scripts/claude-kit/` install layer inside the system boundary, the sync hooks that wire it to the machine, and the Claude Code agent, the working-set repos and `~/.claude` as the actors they connect | [json](c4-containers.json) | [html](c4-containers.html) | [svg](c4-containers.svg) |
| services-slices | architecture | Kit module topology: the playbook contracts and their byte-identical per-kit copies, the `kit/` agents, skills, rules, hooks and settings fragments, the `scripts/claude-kit/` installers and `scripts/hooks/`, with `install/repos.txt` as the working-set inventory and the machine gates as the enforcement | [json](services-slices.architecture.json) | [html](services-slices.architecture.html) | [svg](services-slices.architecture.svg) |
| install-decision-tree | workflow | The bootstrap path: preflight, the OS branch, the provider choice, the scope steps and the verify gates | [json](install-decision-tree.workflow.json) | [html](install-decision-tree.workflow.html) | [svg](install-decision-tree.workflow.svg) |
| install-workflow | workflow | The concrete install chain from `bootstrap.sh`, grouped into steps - prereqs, user kit + kit check, plugins · clones · packs, tracker · ai-tools, per-repo configure and verify - each step citing its `bootstrap.sh` lines | [json](install-workflow.workflow.json) | [html](install-workflow.workflow.html) | [svg](install-workflow.workflow.svg) |
| sync-workflow | workflow | The async knowledge-sync path: a Write/Edit/MultiEdit triggers the PostToolUse hook, which debounces, takes a flock and runs `codegraph sync` + `graphify update`; the Stop hook reads the transcript and writes per-model token totals to `.claude/costs.json` | [json](sync-workflow.workflow.json) | [html](sync-workflow.workflow.html) | [svg](sync-workflow.workflow.svg) |
| install-sequence | sequence | Install in time order: the operator runs `bootstrap.sh`, the kit lands in `~/.claude` with the merged `settings.json`, `kit_check.py` validates it, then the working set is cloned and the repo configured | [json](install-sequence.json) | [html](install-sequence.html) | [svg](install-sequence.svg) |
| sync-sequence | sequence | Sync in time order: the session finishes a tool call, `knowledge-sync.sh` debounces, checks git and syncs both indexes, and the Stop hook bills the session | [json](sync-sequence.json) | [html](sync-sequence.html) | [svg](sync-sequence.svg) |
| knowledge-dataflow | dataflow | Where the knowledge goes: edits in the working tree update the `.codegraph/` and `graphify-out/` indexes, the agent consults them memory-first instead of grep, and records land in `MEMORY.md`, the changelog and `.claude/costs.json` | [json](knowledge-dataflow.json) | [html](knowledge-dataflow.html) | [svg](knowledge-dataflow.svg) |
| runtime-lifecycle | lifecycle | The session runtime states: open, consult-first, write, the PostToolUse sync (fresh, or deferred on a busy flock) and the billed stop, with a graceful no-index fallback | [json](runtime-lifecycle.json) | [html](runtime-lifecycle.html) | [svg](runtime-lifecycle.svg) |

The diagrams are conceptual and source-backed: every component, boundary and edge traces
to this repository's playbooks, to [`kit/`](../../kit/) and to
[`scripts/claude-kit/`](../../scripts/claude-kit/), with all `repositoryReferences` verified
against the pinned revision of `main`. Two standard roles are adapted for a kit
repository and none is invented: **auth** is the trust boundary the kit actually has - the
settings fragments and the deny list rather than a login flow - and the **outbox** is the
`scripts/hooks/` async sync path, where the PostToolUse and Stop hooks with their debounce
and flock stand in for spool-and-deliver.

Authored with Archify, sibling set of the facta Beautiful series. The root
[`README.md`](../../README.md) embeds the system boundary and links the same set.
