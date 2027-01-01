# 17 — Playbooks and patterns

The enterprise patterns catalog, the anti-patterns, and how the agent layer
is expected to work.

Playbook: `PLAYBOOK_DESKTOP_GPUI.md` §19-§21.

## The enterprise patterns

### The shell

The `app`, `admin` and `partner` shells select the UX and the routing.
They never select authorisation: the server decides what the user may do,
and the shell only decides what the user is shown.

### The kill switch

The policy carries a switch that disables the app entirely. It is honoured
before the window opens, and the reason is reported.

### The offline outbox

A write taken offline is persisted with an idempotency key, retried with a
backoff, and collapsed server-side on the retry. A conflict is a marked
state, not a crash.

### The realtime fallback chain

SSE → WebSocket → polling → offline. Every surface works with every
transport, because the corporate network is the common case.

### The diagnostics bundle

One command, one redacted archive, one manifest of contents. The
redaction is at the boundary, so the bundle can be attached to a ticket
without a second review.

### The signed self-update

The manifest is signed, the hash is verified, the version is monotonic, the
swap is staged and the rollback is tested. The key never leaves the CI
job.

### The managed policy

The strongest source wins, the locked keys are locked, and the effective
value carries its provenance so the app can say who set it.

## The anti-patterns

Rejected in code review, every time.

1. **I/O in a render.** A render that fetches, queries or sorts an
   unbounded collection. The render reads pre-computed state; the
   view-model produces it.
2. **A `gpui` import in a portable crate.** It pulls the GPU stack into
   the default gate and breaks the headless run.
3. **A missing `UiStatus` state.** A surface that handles only `Ready` and
   `Error`. Each of the eight states needs a rendering.
4. **A raw key-code branch in a render.** A key sequence binds to a
   registered typed action, or the menu and the shortcut drift apart.
5. **A `cfg(target_os)` outside `crates/platform`.** The portable layers
   stop compiling for every other OS.
6. **A blocking call on the UI thread.** A network call, a SQLite query, a
   large parse. It is a frame stall the user sees.
7. **An unbounded channel or cache.** A queue between the runtime and the
   UI thread, or a cache that never evicts. Both are memory leaks with
   extra steps.
8. **A secret in a config file, a log or a URL.** The token lives in the
   OS keyring and is attached in exactly one place.
9. **An unvalidated deep link.** A URI from another process goes through
   the strict parse, the allowlist and the id check.
10. **A silent fallback.** A degraded keyring, an offline state, a policy
    lock — each is reported, never silently absorbed.
11. **A mutable global.** The app state lives in the entities and the
    view-models, where it is observable and testable.
12. **An unsigned update or a downgrade.** Both are rejected, and the
    rejection is reported.

## Working with the agents

The `.claude` layer is the working surface for this kit: ten agents, the
skills, and the 1:1 command shims.

### The agents

| Division | Agents | What they own |
|----------|--------|----------------|
| core | architect, build-resolver, code-reviewer, planner, tdd-guide | the structure, the gates, the diff review, the plan, the red-green loop |
| client | gpui-threading-reviewer, gpui-ui-reviewer, packaging-updater-reviewer | the concurrency, the rendering, the distribution |
| security | platform-boundary-reviewer | the OS trust boundary |
| testing | test-author | the test tiers |

### The skills

The shared engineering skills (the claim check, the clean-room rebuild, the
corpus retrieval, the debugging, the domain modelling, the grilling, the
learn, the research, the TDD) plus the stack skills (the plan, the review,
the spec, the release prep, the verified status) plus the GPUI-specific set
(the add-slice, the add-view, the add-gpui-action, the platform-port, the
packaging, the gpu-safe-mode, the visual-review).

Each command is a 1:1 shim to a skill. The lint gate enforces the
mapping, so a command can never delegate to a skill that does not exist.

### The routing

The playbooks are consulted **on demand**, never `@`-imported. The routing
rule is `.claude/rules/playbooks.md`: it fires only when a file under the
kit's code roots is touched, and it points at the right playbook. That
keeps the always-on instruction set inside the harness budget — the
instruction-budget gate is what enforces it.

### The gates the agents run

The agent layer and the cargo gates are the same gates: `make ci` is what
the CI job runs, and `make verify` is what proves the template still works
after a rename. An agent that claims a change is done without quoting the
gate output has not verified it.
