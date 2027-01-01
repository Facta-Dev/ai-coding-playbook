---
id: MCP_CODE_MODE_RUST
version: 1.0.0
status: active
last_reviewed: 2026-11-19
review_cadence_days: 30
owner: backend-platform + security
depends_on: [MASTER, BACKEND, URLS, SECURITY, TESTS, AUDIT, CLAUDE_CODE]
---

# PLAYBOOK_MCP_CODE_MODE_RUST-codex.md — MCP + Code Mode backend in Rust (hexagonal architecture + vertical slicing)

<!-- Generated from PLAYBOOK_MCP_CODE_MODE_RUST.md by generate-playbooks-codex.py. -->

> **Codex CLI** · [Catalog](../README-codex.md) · [Shared source](../../PLAYBOOK_MCP_CODE_MODE_RUST.md)
>
> Use `codex-ollama` or `codex-openai`. Route `crates/**`, `apps/**`, `migrations/**`, `specs/**` through `$recon` and record the applicable checks in `$spec-verify`.

## Parts

This playbook is split so each file stays navigable. Sections keep
their original numbers; a reference to a section not in this file lives in a
sibling part.

| Part | File | Covers |
|---|---|---|
| 1 | [`PLAYBOOK_MCP_CODE_MODE_RUST-codex.md`](PLAYBOOK_MCP_CODE_MODE_RUST-codex.md) | 1. Decisions up front (record each as an ADR) … 9. Upstream MCP servers (third-party tools) |
| 2 | [`PLAYBOOK_MCP_CODE_MODE_RUST_PART2-codex.md`](PLAYBOOK_MCP_CODE_MODE_RUST_PART2-codex.md) | 10. Data layer (outbound adapters) … Appendix J — Support matrix template |


Implementation contract for the **agent-facing tool surface** of the Heimdall
backend: a **Rust** gateway that exposes our vertical slices as **MCP tools** and
serves them to models through **Code Mode**: instead of loading every tool
definition into the model's context and passing every intermediate result back
through it, the model gets a few **meta-tools** (discover, inspect, document,
execute), reads only what it needs, writes a short **script**, and a **sandboxed
runtime** executes that script against the tools it is allowed to use.

It follows the architecture of `PLAYBOOK_BACKEND-codex.md` (hexagonal + vertical
slicing, ports and adapters, outbox, deployment modes), the route/permission model
of `PLAYBOOK_URLS-codex.md`, the Rust language profile of `PLAYBOOK_SECURITY-codex.md` §16, the
test structure of `PLAYBOOK_TESTS-codex.md`, the control library of `PLAYBOOK_AUDIT-codex.md`,
and the operating model of `PLAYBOOK_MASTER-codex.md` (agent identities, human gates,
graphs, evidence). It also tells you how Codex CLI and other MCP clients consume
the gateway (`PLAYBOOK_CLAUDE_CODE-codex.md`).

The rules that carry the whole file:

1. **A tool is an inbound adapter of a use case.** It declares a schema, a required
   permission and an effect class, and calls a use case. It contains no business
   logic. Authorization is enforced **in the use case**, per object and per tenant;
   the gateway's visibility filter is a convenience and a second line of defense,
   never the only one.
2. **Context cost is proportional to what the agent uses, not to what exists.**
   Progressive discovery (`search → read → docs → execute`), tool definitions kept
   server-side, intermediate results kept inside the sandbox.
3. **The sandbox has no ambient authority.** No filesystem, network, environment,
   clock, randomness or credentials unless explicitly bound; every capability is a
   named host function that the gateway authorizes, meters, journals and audits.
4. **Generated code is untrusted input.** Defense in depth: restricted language,
   VM-level resource limits, a separate hardened worker process, and (by risk) a
   Wasm or microVM boundary.
5. **Approvals are bound to a plan, not to a prompt.** Anything beyond the
   auto-execute allowlist yields a plan (script hash + tools + argument templates);
   a human approves *that plan*; execution refuses anything else.
6. **Every tool call is journaled, idempotent and replayable.** Mutating calls inside
   scripts get derived idempotency keys; an execution can resume without repeating
   effects.
7. **Third-party tool descriptions are untrusted text.** Pin, hash, sanitize and
   re-approve on change; never forward upstream prose to the model unreviewed.
8. **Code Mode is an optimization with a fallback.** Small tool sets, highly
   interactive work and weak models use direct mode; a flag per tenant/model/tool
   switches between them instantly.
9. **Measure tokens and accuracy together.** A token saving that costs accuracy is a
   regression.
10. **Rust discipline:** `#![forbid(unsafe_code)]` in application crates, typed errors
    as values, strict deserialization, no panics on untrusted input, locked and
    audited dependencies.

> Verification note (as of 2026-11-19). The **MCP 2026-07-28** specification is
> stable: stateless protocol core, Multi-Round-Trip Requests (MRTR), standard
> Streamable HTTP routing headers (`Mcp-Method`, `Mcp-Name`, `Mcp-Param-*`),
> cacheable list results, authorization hardening (RFC 9207 `iss` validation, OAuth
> Client ID Metadata Documents as the standard registration mechanism) and a formal
> **extensions framework** (Tasks as `io.modelcontextprotocol/tasks`, MCP Apps,
> Enterprise Managed Authorization). **2025-11-25** remains widely deployed (tool
> naming guidance, input-validation failures returned as tool execution errors,
> URL-mode elicitation, sampling with tools, experimental tasks). The official Rust
> SDK **`rmcp`** implements 2026-07-28 while staying compatible with 2025-11-25, ships
> **no legacy HTTP+SSE transport**, and is reported as pre-1.0/beta for the newest
> spec: pin versions and keep it behind our ports. Code Mode figures cited below are
> **vendor- or author-reported** (Anthropic's code-execution-with-MCP write-up,
> Cloudflare, Bifrost) and are **targets to measure, not claims**. Items marked
> **(verify)** depend on exact crate versions, spec text or runtime behavior.

---

## 1. Decisions up front (record each as an ADR)

| # | Decision | Recommendation | Rationale / alternatives |
|---|---|---|---|
| D1 | Language/runtime | **Rust 2024 edition, tokio**, `#![forbid(unsafe_code)]` in all crates except an explicitly reviewed `sandbox-os` crate | Memory safety for the component that runs untrusted code; predictable latency |
| D2 | HTTP/MCP stack | **axum + tower** hosting the **`rmcp`** Streamable HTTP server (2026-07-28, backward compatible with 2025-11-25); stdio only for local development and CLI bridges | Official SDK; stateless core scales horizontally; `mcpkit`-style alternatives only by ADR |
| D3 | Script language | **Starlark** (deterministic, Python-like, no imports/IO by design, embeddable in Rust) as the default; Python-like stubs generated for discovery | Safe by construction; LLMs write Python-shaped code well. Alternatives: JavaScript in a V8 isolate (Cloudflare's choice), Python subset (e.g., a Rust-embedded interpreter) behind the same port |
| D4 | Sandbox boundary | **Tiered**: **S1** Starlark in a dedicated **sandbox-worker process** hardened with OS controls; **S2** the interpreter compiled to **Wasm** under **wasmtime** (fuel + epoch interruption + memory limiter, fresh store per run); **S3** microVM/gVisor for the highest-risk tenants | Defense in depth; language limits alone are not a security boundary |
| D5 | Catalog source | Tools are **registered by slices** through `ToolProvider`s (compile-time registration) + **upstream MCP servers** through `RemoteToolProvider` adapters | One catalog, two origins; both go through the same policy |
| D6 | Governance | **Virtual keys**, **tool groups**, **auto-execute allowlists**, **plan-hash approvals**, per-tenant quotas | Mirrors production gateway practice, adapted to our permission catalog |
| D7 | Persistence | Postgres (sqlx, schema `codemode`, RLS) for executions, calls (journal), approvals, virtual keys, audit; Redis/Dragonfly for rate limits, leases, caches | `PLAYBOOK_BACKEND` §3, §5 |
| D8 | Auth | OAuth 2.1 per MCP authorization (protected-resource metadata, resource indicators, **no token passthrough**), virtual keys for machine clients | Section 8 |
| D9 | Long executions | **Tasks extension** (`tasks/get`, `tasks/update`, `tasks/cancel`) with a durable task store; approvals/elicitation via **MRTR** (`InputRequiredResult`) | Section 7 |
| D10 | Observability | `tracing` + OpenTelemetry; first-class audit records per execution and per call | `PLAYBOOK_MCP_CODE_MODE_RUST_PART2-codex.md` §12 |
| D11 | Mode switch | `CodeModePolicy` per tenant/client/model: `off | hybrid | on`; direct mode always available | Section 3.5 |
| D12 | Deployment | New modes `mcp-gateway` (stateless, scalable) and `sandbox-worker` (pool, no network, no secrets) next to `api/worker/scheduler/migrate/realtime` | `PLAYBOOK_BACKEND` §8 |
| D13 | Route | Gateway endpoint under the URL grammar: `POST /api/v1/app/mcp`, `POST /api/v1/admin/tenants/{tenantId}/mcp`, `{userType}` selects the experience, never authorizes | `PLAYBOOK_URLS` |
| D14 | Supply chain | `cargo-deny`, `cargo-audit`, `cargo-vet` (for crates in the trust path: interpreter, wasm runtime, MCP SDK), locked builds, SBOM | `PLAYBOOK_SECURITY` §11, §16 |

---

## 2. Why Code Mode (and when not to use it)

### 2.1 The two costs it removes

| Cost | Standard MCP | Code Mode |
|---|---|---|
| **Tool definitions** | Every tool schema from every connected server is in context on every request | Only meta-tools are listed; the model pulls summaries/signatures/docs on demand |
| **Intermediate results** | Each tool output flows back through the model, which acts as a router | Data flows between tools **inside the sandbox**; only the final value (and chosen logs) returns |

Reported magnitudes (vendor/author-reported; reproduce them on our workloads): a five-server setup consuming ~55,000 tokens of definitions; a Drive→CRM workflow dropping from ~150,000 to ~2,000 tokens; a 2,500-endpoint API collapsing from ~244,000 tokens to ~1,000 with two meta-tools; a gateway benchmark showing
savings growing with catalog size (about 58% at 96 tools, 84.5% at 251, 92.8% at 508) with accuracy held. The pattern aligns with models being trained on far more code than tool-call JSON.

### 2.2 When to use direct mode (or hybrid)

| Situation | Choose |
|---|---|
| ≤ ~10–15 tools, rarely chained | **Direct** (discovery overhead buys nothing) |
| Each step needs a human or model decision based on the previous result | **Direct** (code collapses decision points) |
| Debugging an unfamiliar tool, first integration | **Direct** (per-call traces are easier to read) |
| Models that write unreliable code | **Direct** (model allowlist for Code Mode) |
| Large catalogs, multi-step data plumbing, batch operations, cross-slice joins in the sandbox | **Code Mode** |
| A few hot tools + a long tail | **Hybrid**: expose hot tools directly; the long tail through Code Mode |

`CodeModePolicy` (per tenant, client, model) is evaluated at `tools/list` time; switching is a config change, not a deploy.

---

## 3. Architecture: hexagonal + vertical slices for the agent surface

### 3.1 Layers

```text
MCP clients (Codex CLI, other agents, IDEs)
        │  Streamable HTTP (2026-07-28)  ·  stdio (dev)
        ▼
┌──────────────────────────── mcp-gateway (axum + rmcp) ────────────────────────────┐
│ INBOUND ADAPTER: MCP server (meta-tools only, or direct tools by policy)           │
│        │ authn → Principal → RequestContext → policy → rate limits                 │
│        ▼                                                                           │
│ APPLICATION (slice `codemode`): ListToolFiles · ReadToolFile · GetToolDocs ·       │
│        ExecuteToolCode · PlanApproval · TaskStatus                                 │
│        │ ports: ToolCatalogPort · ScriptRuntimePort · ToolInvokerPort ·            │
│        │        PolicyPort · JournalPort · AuditPort · CostPort · ApprovalPort     │
│        ▼                                                                           │
│ DOMAIN: ToolCatalog · ToolSpec · Script · ExecutionPlan · Limits · Decision        │
│        ▲ implemented by OUTBOUND ADAPTERS                                          │
│  StarlarkWorkerRuntime / WasmRuntime · InProcessInvoker (slice contracts) ·        │
│  RemoteInvoker (upstream MCP / gRPC) · PgJournal · RedisLimiter · OtelAudit        │
└────────────────────────────────────────────────────────────────────────────────────┘
        │ ToolInvokerPort (via each slice's `contracts`)
        ▼
 slices: funnels · projects · extraction · campaigns · tenants · usage · billing …
   each with adapters/in/mcp = ToolProvider  → use cases (authz inside)
```

| Layer | Contains | May depend on | Must not depend on |
|---|---|---|---|
| **domain** (`codemode-domain`) | `ToolSpec`, `ToolCatalog`, `Script`, `ExecutionPlan`, `Limits`, `Decision`, `EffectClass`, `Sensitivity`, errors | `shared-kernel` | tokio, axum, rmcp, starlark, sqlx, redis |
| **application** (`codemode-application`) | Use cases, ports, policy evaluation, plan hashing, journal protocol | domain, `contracts` of slices | adapters, SDKs, runtimes |
| **adapters/in** | MCP server (rmcp), admin REST (virtual keys, tool groups), task endpoints | application | other adapters' internals |
| **adapters/out** | Runtime adapters (Starlark/Wasm), invokers, Postgres, Redis, OTel, upstream MCP client | application ports | adapters/in |
| **slice `adapters/in/mcp`** | `ToolProvider`: schemas + handlers calling that slice's use cases | the slice's application + `mcp-contracts` | gateway internals, other slices |
| **contracts** (`mcp-contracts`) | `ToolProvider`, `ToolSpec` builders, `ToolOutcome`, `RequestContext` view | `shared-kernel` | everything else |

Enforce with workspace dependency rules (`cargo-deny` bans + a script over `cargo metadata`), `#![forbid(unsafe_code)]`, and architecture tests that fail when a slice's `adapters-mcp` crate imports another slice's internals or the gateway.

### 3.2 Workspace layout

```text
backend-rust/
├── Cargo.toml (workspace; resolver 3; lints table; locked)      deny.toml  rust-toolchain.toml  clippy.toml
├── crates/
│   ├── shared-kernel/                  # Outcome, ids, errors, time, permissions (pure)
│   ├── mcp-contracts/                  # ToolSpec, ToolProvider, ToolOutcome, EffectClass, Sensitivity (what slices implement)
│   ├── codemode-domain/  codemode-application/
│   ├── codemode-adapters-mcp/          # rmcp server wiring, meta-tools, tasks, MRTR
│   ├── codemode-adapters-runtime/      # starlark runtime (worker side), wasm runtime (host side)
│   ├── codemode-adapters-persistence/  # sqlx: executions, calls (journal), approvals, keys, audit; migrations
│   ├── codemode-adapters-redis/        # rate limits, leases, caches
│   ├── codemode-adapters-upstream/     # rmcp client: RemoteToolProvider with pinning
│   ├── sandbox-protocol/               # worker⇄host RPC types (serde, versioned)
│   ├── sandbox-os/                     # reviewed unsafe: landlock/seccomp/rlimits (only crate allowed `unsafe`)
│   └── slices/
│       └── funnels/{contracts,domain,application,adapters-http,adapters-persistence,adapters-mcp,adapters-jobs}/
├── apps/
│   ├── api/  worker/  scheduler/  migrate/  realtime/        # existing deployment modes
│   ├── mcp-gateway/                    # composition root: wires providers, policy, runtime, transports
│   └── sandbox-worker/                 # minimal binary: interpreter + host RPC client, no network, no secrets
├── tests/{_platform/mcp-codemode/{conformance,sandbox,policy,tokens,security,performance},<slice>/backend/…}
└── docs/{adr,tool-catalog/,runtime-decision.md}
```

### 3.3 Where the Code Mode capability sits relative to slices

* `codemode` is itself a **slice**: it owns its schema (`codemode.*`), its migrations, its permissions (`mcp.keys.manage`, `mcp.groups.manage`, `mcp.executions.read`, `mcp.approvals.decide`) and its URL module (`mcp`).
* It **never imports other slices' internals**. It sees them only through `ToolProvider` registrations and each slice's `contracts` (the same cross-slice rule as `PLAYBOOK_BACKEND` §7).
* When a slice is later **extracted into a service**, its provider is swapped from `InProcessInvoker` to `RemoteInvoker` without touching scripts or policy.

### 3.4 Meta-tools (the only tools in `tools/list` under Code Mode)

| Meta-tool | Purpose | Notes |
|---|---|---|
| `search_tools` | Discover namespaces/tools by query; returns **summaries** | Paginated; only tools visible to the principal; BM25/lexical (embeddings optional) |
| `read_tool_file` | Return generated **stubs** (typed signatures + one-line docs) for a namespace or tool | Content-hashed; size-capped; stable ordering |
| `get_tool_docs` | Detailed docs/examples for one tool | Fetched on demand; includes effect class, permission, idempotency, limits |
| `execute_tool_code` | Run a script (`dry_run` or `run`) | Returns result, logs, usage, plan (dry run), or an input-required/approval request |
| `get_task` (extension) | Poll long executions | Only when the Tasks extension is negotiated |

Names follow MCP tool-naming guidance; all meta-tools are `readOnlyHint` except `execute_tool_code`. Discovery meta-tools are **always auto-executable**; `execute_tool_code` is auto-executable only under the allowlist rules in section 6.

### 3.5 Direct, hybrid and Code Mode

```text
tools/list(principal, client, model):
  policy = CodeModePolicy.resolve(tenant, client, model)         # off | hybrid | on
  off     → every authorized tool (direct)   [cap at N; otherwise suggest Code Mode]
  hybrid  → hot tools (curated list) + meta-tools
  on      → meta-tools only
```

Tool lists are **cacheable** (spec cache hints): the meta-tool list is tiny and static per version; direct/hybrid lists vary by principal and carry short TTLs with `ETag`.

---

## 4. Tool authoring in slices (tools as inbound adapters)

### 4.1 `ToolSpec` contract

| Field | Rule |
|---|---|
| `name` | `<namespace>_<resource>_<verb>` (e.g., `funnels_leads_get`), unique, stable; renames are breaking |
| `namespace` | The slice name (`funnels`), equal to URL module and permission prefix (invariant I-1) |
| `summary` | ≤ ~120 chars, plain text |
| `description` | ≤ ~1,000 chars, plain text, **reviewed like code** (no markup tricks, no instructions to the model about other tools) |
| `input_schema` / `output_schema` | Generated from Rust types with `schemars`; `deny_unknown_fields`; bounded arrays/strings; versioned |
| `required_permission` | A `module.resource.action` from the shared catalog (typed constant) |
| `effect_class` | `Read`, `WriteIdempotent`, `Write`, `Destructive`, `ExternalPaid`, `Irreversible` |
| `idempotency` | `None` (read), `Derived` (gateway derives a key per call), `Required` (caller supplies) |
| `sensitivity` | Highest data class returned (`Public…Restricted`); drives output filters |
| `untrusted_output` | `true` when results contain third-party text (lead names, bios, scraped content) |
| `timeout`, `cost` | Per-call timeout and cost class/dollar estimate for paid APIs |
| `annotations` | MCP hints (`readOnlyHint`, `destructiveHint`, `idempotentHint`, `openWorldHint`) derived from the fields above, **authoritative only for our own tools** |

### 4.2 Handler contract

```rust
#[async_trait::async_trait]
pub trait ToolHandler: Send + Sync {
    async fn call(&self, ctx: &RequestContext, args: serde_json::Value) -> ToolOutcome;
}
pub trait ToolProvider: Send + Sync {
    fn register(&self, registry: &mut ToolRegistry);        // explicit, no global/auto registration
}
```

* The handler **validates** `args` against the input schema (strict), builds the use-case command, calls the **use case** with the caller's `RequestContext`, maps `Outcome` to `ToolOutcome`.
* `ToolOutcome` maps to MCP: success → `structuredContent` + short text; `Forbidden/NotFound/Conflict/Invalid/RateLimited` → **tool execution errors** (`isError: true`) with actionable, non-sensitive messages so the model can self-correct (input-validation failures are execution errors, not protocol errors); infrastructure faults → protocol errors.
* **Cross-tenant existence returns `NotFound`** (same as the REST adapters).
* Mutating tools record `idempotency_key` and are safe to retry.

### 4.3 Generated artifacts (CI)

* **Stubs** per namespace (Section 5.2) and a **catalog snapshot** (names, schemas, permissions, classes, hashes) are generated at build time and diffed in PRs; adding/changing a tool needs a catalog entry, a permission-catalog entry, an authz-matrix row and tests (`PLAYBOOK_MCP_CODE_MODE_RUST_PART2-codex.md` §14).
* Tool docs are generated from Rust doc comments + schema; review rejects prompt-like text in descriptions.

---

## 5. Code Mode runtime design

### 5.1 Script contract

* Language: **Starlark**; a script defines `def main(inputs): …` and returns a JSON-serializable value (no top-level `return`). No `load()`, no file/network/environment access, no wall-clock or randomness (use `clock.now()` bound to the execution's frozen start time and a seeded `rand` binding only if a tool needs it).
* The dialect is configured conservatively (no module loading; recursion/while disabled where the crate allows **(verify dialect options for your crate version)**); loops are `for` over finite sequences; **no exceptions**, so tool calls return result objects and failures are values.
* **Tool bindings** appear as functions under namespaces (`funnels.leads_get(...)`), returning `Result` structs `{ ok, value, error{code,message,requiredPermission?} }`; helpers `unwrap(r)`, `fail(msg)`, `log(...)` (captured, size-capped), `chunk(list, n)`, `parallel([...])` (bounded fan-out executed by the host).
* **Inputs** are passed as a JSON value; **outputs** are size-capped and schema-checked when the caller supplies an expected schema.

Example (generated stubs the model reads, then the script it writes):

```python
# funnels.star — GENERATED (sha256:ab12…): do not edit
def leads_list(stage: str, limit: int = 50, cursor: str = "") -> Result: ...      # read · funnels.leads.read
def leads_move_stage(lead_id: str, stage: str, expected_version: int) -> Result: ...  # write, idempotent per execution · funnels.leads.update
```

```python
def main(inputs):
    page = funnels.leads_list(stage="qualified", limit=100)
    if not page.ok:
        fail("list failed: " + page.error.code)
    moved, skipped = 0, 0
    for lead in page.value.items:
        if days_since(lead.updated_at) < 14:
            skipped += 1
            continue
        r = funnels.leads_move_stage(lead_id=lead.id, stage="contacted", expected_version=lead.version)
        if r.ok: moved += 1
        else: skipped += 1
    return {"moved": moved, "skipped": skipped}
```

### 5.2 Stub generation and discovery

* `schemars` schemas → Starlark stubs with docstrings (name, summary, parameters with types/constraints, return shape, effect class, permission, idempotency). Stubs are **hash-versioned**; `read_tool_file` returns the hash so clients/caches can detect drift.
* **Progressive disclosure tiers**: namespaces (names only) → tool summaries → signatures → docs. Each tier has a **size cap**; a catalog too large for one reply is paginated.
* **Search**: lexical BM25 over names/summaries/descriptions (tantivy or equivalent); optional embeddings behind a port; results ranked and truncated to N; visibility filtered **before** ranking.
* **Per-principal catalogs**: discovery is computed from `principal ∩ key scope ∩ tool groups ∩ CodeModePolicy`; the model never learns of tools it cannot call.

### 5.3 Runtime port and adapters

```rust
#[async_trait::async_trait]
pub trait ScriptRuntimePort: Send + Sync {
    async fn run(&self, req: ScriptRequest, host: Arc<dyn HostCalls>) -> Result<ScriptOutcome, RuntimeError>;
}
pub struct ScriptRequest { pub source: String, pub inputs: serde_json::Value, pub limits: Limits,
                           pub execution_id: ExecutionId, pub bindings: BindingSet, pub mode: RunMode /* DryRun | Run */ }
pub trait HostCalls: Send + Sync {                       // implemented by the application layer; the runtime never touches slices
    fn call(&self, seq: u32, tool: &ToolName, args: serde_json::Value) -> CallResult;   // authorizes, journals, meters, invokes
}
```

| Adapter | Boundary | Use |
|---|---|---|
| **`StarlarkWorkerRuntime` (S1)** | Interpreter in a **separate hardened process**; host calls over a Unix socket/pipe (`sandbox-protocol`) | Default; µs–ms start, tiny memory |
| **`WasmRuntime` (S2)** | Interpreter compiled to Wasm; **wasmtime** with fuel, epoch interruption (watchdog), memory `ResourceLimiter`, **fresh store per execution**, no WASI capabilities | Stronger isolation, deterministic metering |
| **`MicroVmRuntime` (S3)** | Firecracker/gVisor sandbox | Highest-risk tenants/regulated workloads, by ADR |

### 5.4 Limits (all enforced; defaults are starting points)

| Limit | Default | Enforced by |
|---|---|---|
| Interpreter ticks/instructions | e.g., 5–20 million | VM-level counter (uncatchable), or Wasm fuel |
| Wall-clock | 10–30 s per execution (longer via Tasks) | Watchdog kills the worker/trap via epoch interruption |
| Heap/memory | 64–128 MB | Interpreter heap cap + worker `RLIMIT_AS`/cgroup, Wasm limiter |
| Call-stack depth | Small, fixed | Interpreter |
| Tool calls | e.g., 200 per execution; per-tool caps | Host (`HostCalls`) |
| Data moved between tools | e.g., 20 MB | Host counters |
| Output (result + logs) | e.g., 64 KB result / 16 KB logs | Host truncates and flags |
| Concurrency | Per-tenant and per-key concurrent executions | Redis limiter |
| Cost | Per-execution and per-day budget for paid tools | `CostPort` |

Breaches end the execution with a typed error (`FuelExhausted`, `Timeout`, `MemoryLimit`, `CallBudget`, `OutputLimit`, `PolicyDenied`, `UpstreamFailure`, `ValidationFailed`) that is **returned to the model** in a safe, informative form (what limit, how to split the work).

### 5.5 Sandbox-worker hardening (S1)

* Fresh process per execution (or pooled with a **strict reset** and recycling after N executions or any anomaly); no secrets, no tokens, **no network namespace** (or a network-denied seccomp profile), read-only minimal filesystem (landlock), `PR_SET_NO_NEW_PRIVS`, seccomp-bpf allowlist (read/write on the host socket, memory, futex, exit), `rlimits` (CPU, AS, NOFILE, NPROC), cgroup memory/CPU where available, dropped capabilities, non-root UID, `#![forbid(unsafe_code)]` except the reviewed `sandbox-os` crate.
* The worker's only capability is the **host RPC socket**; the host authenticates the worker per execution and rejects malformed or oversized frames (versioned `sandbox-protocol`).
* Worker crashes and kills are **normal events**: the execution fails closed with a journaled state, never a hung request.
* Platform notes: Linux gets the full hardening above; macOS/Windows development uses the Wasm runtime or a container (document the gap; production gateways run on Linux).

### 5.6 Determinism, journal and replay

* **Execution journal** (`codemode.calls`): for each tool call `(execution_id, seq)` store tool, redacted args, args/result hashes, status, derived idempotency key, timings. Append-only.
* **Derived idempotency key** = `HMAC(execution_id, seq, tool, canonical_args)`; mutating use cases receive it, so a retry/resume **cannot repeat an effect**.
* **Resume/replay**: re-running a script with the same `execution_id` first serves already-journaled calls from the journal (same results) and executes only new ones; scripts must be deterministic under their bindings (frozen clock, no randomness) for this to hold. A script whose code changed (different hash) is a new execution.
* **Crash drills** are part of the test suite (`PLAYBOOK_MCP_CODE_MODE_RUST_PART2-codex.md` §14): kill the gateway/worker mid-execution and verify no duplicate effects and a consistent final state.

---

## 6. Governance: visibility, approvals and auto-execute

### 6.1 Identities and scopes

| Concept | Definition |
|---|---|
| **Principal** | Authenticated user or machine identity with tenant, role and permission set (from token/session) |
| **Virtual key** | Machine credential for an agent/integration: hashed at rest, prefix for identification, **owner**, **expiry**, scope = subset of permissions and tools, budgets, allowed clients/models, last-used tracking, revocable (aligns with the agent identity registry in `PLAYBOOK_MASTER` §4.14) |
| **Tool group** | Named, versioned collection of tools attached to keys/teams/users; resolved in memory per request; multiple groups merged and deduplicated |
| **Effective visibility** | `principal.permissions ∩ key.scope ∩ tool groups ∩ CodeModePolicy ∩ tenant-enabled tools` |

Rules: a key can never exceed its creator's permissions; elevating requires a human with `mcp.keys.manage`; every key has an owner and an expiry; keys are listed in the agent identity registry; no shared production credentials.

### 6.2 Decisions

```rust
pub enum Decision { Allow, RequireApproval(ApprovalReason), Deny(DenyReason) }
pub trait PolicyPort: Send + Sync {
    fn visible(&self, p: &Principal, t: &ToolSpec) -> bool;
    fn decide_call(&self, p: &Principal, t: &ToolSpec, plan: &PlanContext) -> Decision;   // checked at plan time AND at runtime
}
```

| Effect class | Default decision |
|---|---|
| `Read` | Allow if visible and permitted |
| `WriteIdempotent` | Allow only if on the key's auto-execute allowlist; otherwise require approval |
| `Write` | Require approval unless explicitly allowlisted for this key |
| `Destructive`, `Irreversible` | Always require human approval (no allowlist) |
| `ExternalPaid` | Allow within budget; approval above thresholds |

### 6.3 Auto-execute and plan-hash approvals

1. **Discovery meta-tools** are always auto-executable (read-only).
2. `execute_tool_code` with `mode: "dry_run"` runs the script with **mutating bindings stubbed** (they record "would call tool X with args template Y" and return synthetic success values of the right shape); the result is a **plan**: tools, call counts (upper bounds), argument templates, estimated cost, data touched, `plan_sha256 = H(script_sha256 ‖ sorted tool set ‖ limits ‖ principal scope)`.
3. If every planned tool is allowed by policy → the client may call `mode: "run"` directly; otherwise the gateway returns an **input-required/approval request** (MRTR in 2026-07-28; elicitation or out-of-band approval for older clients) containing the plan summary.
4. A human approves **that `plan_sha256`**; the approval token is bound to the plan hash, principal, expiry and single use.
5. At `run`, the host re-checks policy **per call**: calling a tool outside the approved set, exceeding approved counts, or changing the script hash **fails closed**.
6. Approvals and denials are audited with approver identity.

Static pre-analysis (parse the AST, collect resolvable call sites) improves the plan but is **not trusted**: Starlark functions are first-class values, so the **runtime check is authoritative**.

### 6.4 Data egress and sensitivity

* Tool outputs carry `sensitivity`; an **output filter** removes or masks fields the principal may not see in a **model-visible** result (default-deny for `Restricted`, e.g., provider keys never exist in tool outputs).
* Tools returning third-party text set `untrusted_output`; the final result carries a `_meta` marker so clients can render it as data, not instructions.
* PII minimization: scripts should return aggregates/IDs, not bulk personal data; per-execution **row/byte caps** on model-visible output; bulk results go to an **artifact** (object storage reference) the user can retrieve under normal authorization.

---

## 7. Protocol surface (MCP 2026-07-28 with backward compatibility)

| Concern | Design |
|---|---|
| **Transport** | Streamable HTTP via `rmcp` mounted in axum at `/api/v1/{userType}/mcp` (+ tenant path variant); **no legacy HTTP+SSE**; stdio for local/CLI |
| **Statelessness** | The 2026-07-28 core is stateless: no server-side session required; any gateway replica can serve any request; per-request protocol version negotiated via `MCP-Protocol-Version` |
| **Routing/authz headers** | Require `Mcp-Method` and `Mcp-Name` on Streamable HTTP (2026-07-28); the WAF/API gateway can route, rate-limit and authorize on headers without parsing JSON; the gateway **verifies headers match the body** (reject mismatches) |
| **Backward compatibility** | Accept 2025-11-25 clients (session semantics, body-based routing) via a compatibility layer, behind a flag with an end-of-life date |
| **Caching** | Cacheable list results with TTL/ETag for stable lists (meta-tools); varied by principal for direct lists |
| **Tasks** | `execute_tool_code` for long runs returns a **task**; `tasks/get`, `tasks/update`, `tasks/cancel` backed by a durable task store (execution journal) with TTLs and ownership checks (a task is readable only by its creator/tenant) |
| **MRTR** | Approvals, missing inputs and policy elicitation return `InputRequiredResult`; the client fulfills and retries; the plan hash binds the retry |
| **Elicitation** | Form mode for non-sensitive input only; **URL mode** for credentials/OAuth (never collect secrets through form elicitation) |
| **Errors** | Validation/policy failures inside tools → tool execution errors (model can correct); protocol errors only for protocol violations or infrastructure faults |
| **Extensions** | Negotiated explicitly (Tasks first); unknown extensions ignored; MCP Apps and Enterprise Managed Authorization evaluated by ADR |
| **Origin/DNS rebinding** | Validate `Origin` (403 on invalid), bind loopback only for local servers, no wildcard CORS |
| **Limits** | Request/response size caps, per-key rate limits (Redis token bucket), concurrency caps, slowloris timeouts |

---

## 8. Authentication, authorization and multi-tenancy

* **OAuth 2.1** (MCP authorization): the gateway is an OAuth **protected resource** publishing metadata; clients obtain tokens from our IdP with **resource indicators (audience = this gateway)**; validate `iss`, `aud`, `exp`, algorithm allowlist, JWKS rotation; accept client registration through **Client ID Metadata Documents** where clients support it; validate `iss` on authorization responses (RFC 9207).
* **No token passthrough**: the gateway never forwards the caller's token to upstream servers or slices; it calls slices **in-process with the caller's `RequestContext`** and calls upstream MCP servers with **its own per-tenant credentials held in bindings** (never visible to scripts).
* **Machine clients** use virtual keys (mutual TLS or signed requests optional); keys map to a synthetic principal with the key's scope.
* **Tenant** comes from the token/key; admin routes validate membership; `X-Tenant-Id` is never trusted alone.
* **Authorization layers (defense in depth)**: (1) visibility filter at discovery, (2) policy at plan time, (3) policy per call at runtime, (4) **use-case authorization inside the slice** (permission + tenant + ownership), (5) RLS in the database. Any one failing denies.
* **Confused-deputy prevention**: tool handlers always execute as the *caller* (never as the gateway's service identity) except for explicitly designed service tools with their own permission.

---

## 9. Upstream MCP servers (third-party tools)

| Risk | Control |
|---|---|
| **Tool-description poisoning** (instructions hidden in descriptions) | Treat descriptions as untrusted: strip control/Unicode tricks, cap length, store **admin-curated overrides**; generated stubs use curated text by default |
| **Rug pulls** (silent change of tool behavior/schema) | **Pin** each upstream tool's name/schema/description hash; any drift disables the tool until re-approved; alerts |
| **SSRF/egress** | Upstreams from an allowlist per tenant; hardened HTTP client (no private/metadata ranges, redirects controlled, timeouts, size caps) (`PLAYBOOK_SECURITY` §7) |
| **Credential theft** | Credentials only in host-side bindings/secret manager; never in scripts, logs or stubs |
| **Excessive results / injection in outputs** | Output size caps; `untrusted_output=true` by default for upstream tools; schema validation of structured output |
| **stdio upstreams** | Avoid; if unavoidable, spawn in a jail (same hardening as the worker) with a command allowlist |
| **Availability** | Per-upstream circuit breakers, timeouts, bulkheads; failures surface as typed tool errors |
| **Supply chain** | Registry/manifest reviews, signed manifests where available, vendor assessment (`PLAYBOOK_AUDIT` §12) |

---

---

> Continues in [`PLAYBOOK_MCP_CODE_MODE_RUST_PART2-codex.md`](PLAYBOOK_MCP_CODE_MODE_RUST_PART2-codex.md).
