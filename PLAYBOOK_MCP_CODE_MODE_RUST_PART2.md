---
id: MCP_CODE_MODE_RUST_PART2
version: 1.0.0
status: active
last_reviewed: 2026-11-19
review_cadence_days: 30
owner: backend-platform + security
depends_on: [MCP_CODE_MODE_RUST]
---

# PLAYBOOK_MCP_CODE_MODE_RUST_PART2.md — PLAYBOOK_MCP_CODE_MODE_RUST.md — MCP + Code Mode backend in Rust (hexagonal architecture + vertical slicing) (part 2)

> Part 2 of 2. Main entry: [`PLAYBOOK_MCP_CODE_MODE_RUST.md`](PLAYBOOK_MCP_CODE_MODE_RUST.md). Covers: 10. Data layer (outbound adapters) … Appendix J — Support matrix template.

## 10. Data layer (outbound adapters)

* **Schema `codemode`** (own migrations, own DB role, RLS on `tenant_id`): `executions`, `calls` (journal), `approvals`, `virtual_keys` (hashed), `tool_groups`, `catalog_snapshots`, `upstream_pins`, `audit_events`, `tasks`.
* **sqlx** with compile-time checked queries (offline mode in CI), explicit transactions per use case, `SET LOCAL app.tenant_id` per transaction, no dynamic SQL from input, forward-only migrations (expand/contract) run only by the `migrate` mode.
* **Retention**: journals keep hashes + redacted arguments by default; raw arguments/results only when a tool opts in with a retention class; purge jobs honor privacy policy and data-subject requests (`PLAYBOOK_AUDIT` §13); audit events are append-only with retention per policy.
* **Redis/Dragonfly**: token buckets (per key/tenant/tool), concurrency semaphores, catalog caches, leader leases for background jobs; keys `heimdall:{env}:codemode:{purpose}:{id}`, TTLs everywhere, ACL users per slice, TLS; **the database remains the source of truth**.
* **Idempotency/outbox** as in `PLAYBOOK_BACKEND` §5–§6: executions that mutate publish domain events through each slice's outbox as usual (the gateway doesn't bypass it).

---

## 11. Deployment modes and operations

| Mode | Runs | Scales by | Notes |
|---|---|---|---|
| `mcp-gateway` | Transport, auth, policy, catalog, journal, invokers | Request rate | Stateless; any replica serves any request; behind WAF/API gateway using `Mcp-*` headers |
| `sandbox-worker` | Interpreter processes | Concurrent executions | No network, no secrets; separate node pool/cgroup; autoscale on queue depth |
| `api`, `worker`, `scheduler`, `migrate`, `realtime` | As in `PLAYBOOK_BACKEND` §8 | — | Slices stay the system of record |

* **Kill switches** (config, no deploy): global Code Mode off, per tenant/key/model/tool off, fallback to direct mode for allowed tools, disable an upstream, revoke a key, pause executions, drain workers.
* **Capacity**: bounded queue in front of workers; shed load with `RateLimited` tool errors and `Retry-After`; per-tenant fairness.
* **Rollout**: ship runtime changes behind a flag per tenant; canary with shadow execution (dry-run both old/new runtime and compare plans/results) before switching.
* **Containers**: static/minimal images, non-root, read-only FS; the worker image has no shell/package manager; Linux production only for hardened sandboxes.

---

## 12. Observability, audit and cost

### 12.1 Audit (first-class, append-only)

Per **execution**: `execution_id`, tenant, principal/key, client/model, parent MCP request ID and trace parent, script hash, plan hash, approvals (who/when), mode, state, outcome, limits hit, ticks/wall/memory, bytes in/out, total cost.
Per **call**: seq, tool, namespace, effect class, args hash + redacted args, result hash/size, status/error code, latency, idempotency key, upstream (if any), cost.
Records are tamper-evident (hash chain per tenant or WORM export), searchable, and feed the evidence store (`PLAYBOOK_TESTS` §10, `PLAYBOOK_AUDIT` §8).

### 12.2 Telemetry

* `tracing` spans per meta-tool and per tool call, propagated with the MCP request ID and `traceparent`; correlation ID returned in errors (invariant I-9).
* Metrics: catalog bytes/tokens served per session, discovery cache hit rate, executions by outcome, limit hits (ticks/time/memory/calls), policy denials/approvals, approval latency, sandbox kills/crashes, upstream latency/errors/pin drifts, tokens-exposed estimate, **cost per execution and per tenant**, queue depth.
* Alerts: spike in denials (probing), pin drift, worker anomaly, journal write failures, approval backlog, budget exhaustion.

### 12.3 Token-efficiency measurement

Maintain a **benchmark harness** (section 14.4): for fixed task suites at 100/250/500 tools, measure model-visible tokens (definitions + intermediate results + final), cost, latency and **pass rate** in direct vs Code Mode; store in the evidence bundle; regressions fail CI.

---

## 13. Security

Aligned with `PLAYBOOK_SECURITY.md` §4–§16 and `PLAYBOOK_MASTER` §4.14; Code Mode specifics:

### 13.1 Threat model

| Threat | Controls |
|---|---|
| **Sandbox escape / resource abuse by generated code** | Restricted language, VM limits, hardened separate process (S1) / Wasm boundary (S2) / microVM (S3), no ambient authority, kill on breach, fuzzing and abuse corpus |
| **Privilege escalation through scripts** | Per-call policy + use-case authorization + RLS; tools run as the caller; no service-identity shortcuts; no `load`, no host reflection |
| **Prompt injection via tool outputs or scraped data** | Outputs are data; `untrusted_output` markers; scripts can't change policy/approvals; approvals bound to plan hash; sensitive actions require human approval; final results capped and filtered |
| **Tool-description poisoning / rug pulls** | Curated descriptions, schema pinning, re-approval on drift |
| **Confused deputy / token passthrough** | Resource-indicator audience binding; no token forwarding; caller-context invocation |
| **Data exfiltration** | No network in the sandbox; egress only via authorized tools; output filters and caps; sensitivity classes; artifact retrieval under normal authz |
| **Cross-tenant leakage** | Tenant from token; per-tenant catalogs/journals/quotas; RLS; tenant-isolation sweeps over every meta-tool |
| **DoS / cost runaway** | Limits, quotas, budgets, rate limits, fairness queues, circuit breakers |
| **Replay/duplicate effects** | Derived idempotency keys, journal, DB constraints |
| **Header/body mismatch and routing abuse** | Verify `Mcp-Method/Name` against the body; reject; normalize |
| **DNS rebinding / origin attacks** | Origin validation, loopback binding for local servers |
| **Supply chain (interpreter, wasm runtime, MCP SDK)** | `cargo-vet`/audit for trust-path crates, locked builds, SBOM, cooldown for new versions, reproducible builds |
| **Secrets leakage** | Bindings hold credentials; redaction in logs/audit; secrets never in stubs, scripts or outputs |

### 13.2 Rust profile (extends `PLAYBOOK_SECURITY` §16)

* `#![forbid(unsafe_code)]` everywhere except `sandbox-os` (reviewed, fuzzed, minimal); `clippy` with `unwrap_used`, `expect_used`, `panic`, `indexing_slicing`, `arithmetic_side_effects` as errors in non-test code; checked arithmetic for sizes/budgets.
* `serde` with `deny_unknown_fields`; size/depth limits on all inbound JSON; separate wire and domain types; `secrecy`/`zeroize` for secrets; constant-time comparisons (`subtle`); `argon2` for hashing key material where applicable (keys are random ≥ 256-bit and stored as hashes).
* Panics are availability bugs: `catch_unwind` at task boundaries is a safety net, not control flow; the worker treats any panic as a kill + journal entry.
* Build: `cargo build --locked`, `cargo deny` (advisories, licenses, bans, sources), `cargo audit`, `cargo vet` for the trust path, `cargo geiger` report, fuzz targets (`cargo-fuzz`) for: script parser/stub generator, schema validator, host RPC frame decoder, journal canonicalization, header/body matcher.

### 13.3 Secrets and keys

Upstream credentials and signing keys in the secret manager/KMS; per-tenant upstream credentials envelope-encrypted; virtual-key secrets shown once and stored hashed; no secrets in configs, images, logs, stubs or errors.

---

## 14. Testing strategy

Follows `PLAYBOOK_TESTS.md`; slice tests stay in `tests/<slice>/backend/…`, gateway suites in `tests/_platform/mcp-codemode/`.

### 14.1 Levels

| Level | Scope | Tooling |
|---|---|---|
| **Unit** | Domain (plan hashing, decisions, limits), application use cases with fakes, stub generator, schema→stub mapping | `cargo nextest`, `proptest`, `insta` snapshots |
| **Architecture** | Crate dependency rules, `forbid(unsafe_code)`, no slice-internals imports from `adapters-mcp`, no rmcp types in application | `cargo-deny`, `cargo metadata` script |
| **Tool contract** | Every `ToolSpec` has schema, permission, class, tests; handler rejects unknown fields; Outcome→ToolOutcome mapping; cross-tenant → NotFound | table-driven tests generated from the catalog |
| **Protocol conformance** | `tools/list`, `tools/call`, caching, MRTR, tasks, header/body checks, version negotiation, 2025-11-25 compatibility, Origin checks | rmcp client + official conformance suites **(verify availability)** |
| **Sandbox abuse corpus** | Infinite/long loops, giant allocations, deep recursion attempts, huge strings/lists, attempts to import/load, reflection/introspection tricks, timing probes, host-RPC frame fuzzing, worker kill during host call | custom corpus + fuzzers, run against S1 and S2 |
| **Policy/authz** | Visibility ∩ scope ∩ groups; per-call enforcement; plan-hash approval single-use/expiry; tool-group merge/dedupe; virtual-key scope ≤ creator; authz-matrix rows for every tool | generated matrix |
| **Tenant isolation** | Two tenants probe catalogs, journals, tasks, approvals, upstream configs, caches, audit | sweep suite |
| **Journal/replay** | Deterministic replay, derived key stability, crash/resume without duplicate effects | property tests + crash drills |
| **Upstream MCP** | Pin drift detection, description sanitization, SSRF blocklist, timeouts, circuit breakers, poisoned-description corpus | WireMock/test servers |
| **Prompt-injection corpus** | Tool outputs and scraped text containing instructions; verify no policy/approval/plan changes, outputs marked untrusted, caps enforced | custom |
| **Differential** | Same task in direct vs Code Mode yields equivalent effects/results (modulo ordering) | harness |
| **Performance** | Gateway p50/p95/p99, worker start latency, throughput per core, memory per execution, queue behavior under load | `criterion`/`divan`, k6 |
| **Resilience** | Redis/DB/upstream failures, worker pool exhaustion, slow consumers, clock skew | fault injection |
| **E2E** | Claude Code (or an MCP client) completes representative workflows via Code Mode against an ephemeral stack | scripted clients |

### 14.2 Rules

No production data; every tool has contract + authz + tenant tests; sandbox corpus runs on every runtime adapter and on every interpreter/wasmtime version bump; flaky tests quarantined with owner/expiry; the **abuse corpus only grows** (every incident adds a case).

### 14.3 Evidence

Conformance reports, corpus results, fuzz run summaries, benchmark results, audit-completeness checks and approvals feed the release evidence bundle (`PLAYBOOK_TESTS` §10, `PLAYBOOK_AUDIT` §8).

### 14.4 Token and accuracy benchmark (methodology)

1. Fixed catalogs of ~100, ~250 and ~500 tools (synthetic + real schemas), fixed task suite with deterministic checkers.
2. Run each task in **direct** and **Code Mode** with the same model/prompt budget; record model-visible input tokens, output tokens, tool-call rounds, latency, cost, **pass rate**.
3. Report savings per catalog size; **gate**: pass rate must not drop versus direct mode; track tokens per successful outcome.
4. Re-run on model upgrades and on every runtime/catalog change; store results in the evidence bundle.

---

## 15. CI/CD and release governance

| Stage | Gate |
|---|---|
| Pre-commit | `cargo fmt`, clippy (deny set), secrets scan |
| Pull request | Build `--locked`, unit/architecture/tool-contract tests, `cargo deny/audit`, catalog + stub snapshot diff, permission-catalog parity, SAST, fuzz smoke (time-boxed) |
| Main | Integration (Testcontainers: Postgres, Redis), protocol conformance, sandbox corpus (S1/S2), SBOM, image build + scan |
| Nightly | Full corpus + extended fuzzing, tenant-isolation sweep, benchmark harness, resilience, performance, `cargo vet` refresh |
| Release candidate | All above + signing/attestation, evidence bundle, canary plan |
| Release | Staged rollout by tenant flag (shadow dry-run comparison → canary → all), health gates, kill switches ready |
| Post-release | Denial/approval metrics, limit-hit rates, crash/kill rates, cost anomalies, token benchmark drift |

Runbooks: sandbox escape suspicion (disable runtime, revoke keys, forensic journal), upstream pin drift, approval backlog, cost runaway, worker pool exhaustion, interpreter/wasmtime CVE (emergency upgrade), key leak, protocol-version incompatibility with a major client.

---

## 16. Governance and compliance

* **Ownership**: CODEOWNERS for `codemode-*`, `sandbox-*`, `mcp-contracts`, policy/approval code, `deny.toml`, runtime ADRs, tool catalog snapshots; mandatory security review for any sandbox, policy, approval, upstream or protocol change; new tools require owner + permission-catalog entry.
* **Compliance mapping** (`PLAYBOOK_AUDIT` §4): logical access (keys, permissions, approvals), change management (catalog snapshots, staged rollout), logging/monitoring (audit + telemetry), secure SDLC (fuzz, SAST, supply chain), availability (kill switches, quotas), privacy (retention, data-minimizing outputs, DSAR cascade), vendor management (upstream MCP servers, interpreter/wasm runtime), AI governance (human approvals, agent identity registry, cost controls).
* **Agent identity registry**: every virtual key and routine has owner, scope, expiry and audit trail; quarterly review; automatic expiry.
* **Quality KPIs**: tokens per successful outcome, pass rate vs direct mode, approval rate/latency, denial rate, sandbox kills per 1,000 executions, replay-consistency failures (target 0), cost per accepted workflow, time-to-detect pin drift.
* **CRA**: server-side software is outside "product with digital elements" in most SaaS cases, but any distributed gateway artifact (self-hosted, on-prem) may fall in scope; confirm with counsel (`PLAYBOOK_AUDIT`; reporting obligations from 2026-09-11, most others from 2027-12-11).

---

## 17. Working with Claude Code and other MCP clients

* **Consuming the gateway from Claude Code**: add the Streamable HTTP endpoint as a project-scoped MCP server (`.mcp.json` in the repo, OAuth sign-in or a virtual key from the secret store, never committed); restrict which tools/permissions the kit's agents can call via the key scope; keep MCP servers allowlisted in managed settings; tool-search/deferred loading on the client side complements server-side Code Mode but doesn't replace governance.
* **Server-side vs client-side code execution**: Claude-side programmatic tool calling and code-mode workflows reduce round trips for clients that support them; our gateway provides the **same behavior to any MCP client** (including models/clients without a code-execution tool) with **our** governance, audit and sandbox: prefer it for production data access.
* **Kit alignment** (`PLAYBOOK_CLAUDE_CODE`, `PLAYBOOK_MASTER` §5): path-scoped rule for `backend-rust/**`; roles: test-writer edits tests, implementer edits source, integrator owns workspace/deny/CI, security reviewer approves sandbox/policy changes; hooks and settings remain human-owned.
* **Skills**: `new-mcp-tool` (spec → `ToolSpec` → handler → permission catalog → stubs snapshot → tests), `new-slice-rust` (crate scaffold + architecture tests), `sandbox-abuse-case` (add a corpus case + regression), `token-benchmark` (run harness and compare), `upstream-pin-review` (diff and approve a pin change).
* **Agents**: `contract-guardian` verifies catalog ↔ permission-catalog ↔ OpenAPI/route parity; `security-reviewer` runs the sandbox/policy checklist; `playbook-reviewer` cites sections.
* **Graphs**: use the feature-delivery graph with the security fan-out (`PLAYBOOK_MASTER` §6.1–§6.2) for any change under `codemode-*`/`sandbox-*`; Code Mode itself is a node-friendly pattern for **our own agent workflows** over Heimdall (read-only first, plan-hash approval for writes).
* **Specs** list: tools added/changed (names, schemas, permissions, classes, idempotency, sensitivity, untrusted flag), limits impacted, policy/approval implications, benchmark impact, tenant-isolation and abuse-corpus additions, and test levels per AC.

---

## 18. Anti-patterns (reject in review)

| Anti-pattern | Why it fails |
|---|---|
| Business logic inside tool handlers or the gateway | Duplicated rules, bypassed invariants |
| Authorizing only at discovery/visibility | Hidden tools still callable; confused deputy |
| Running tools as the gateway's service identity | Privilege escalation |
| Forwarding the user's token to upstreams/slices (token passthrough) | Audience confusion, lateral movement |
| Giving scripts network, filesystem, env, clock or randomness | Ambient authority, nondeterminism, exfiltration |
| Relying on the interpreter's language limits as the only boundary | Language sandboxes have bugs; need process/Wasm/microVM layers |
| Approving "the prompt" or "the tool list" instead of the plan hash | TOCTOU: the executed code differs from what was approved |
| Treating MCP annotations from third parties as trusted | Malicious server can claim `readOnly` |
| Unpinned upstream tool descriptions | Poisoning and rug pulls |
| Returning bulk records or secrets to the model | Cost, privacy and leakage |
| Mutating calls without derived idempotency keys | Duplicate effects on retry/resume |
| One global sandbox process shared across tenants | Cross-tenant contamination |
| Enabling Code Mode for every model/tool by default | Accuracy and debuggability regressions |
| No kill switch or direct-mode fallback | Incident with no mitigation |
| Measuring tokens without accuracy | Optimizing the wrong thing |
| `unwrap()`/`expect()`/indexing on untrusted data | Panics as DoS |
| Hand-written tool schemas drifting from Rust types | Contract drift |

---

## 19. Definition of done and checklists

### 19.1 Tool DoD

- [ ] Spec names the use case, namespace, permission, effect class, idempotency mode, sensitivity, untrusted-output flag, limits and test levels per AC.
- [ ] `ToolSpec` and handler are an adapter only; use case enforces permission + tenant + ownership; cross-tenant → NotFound.
- [ ] Schemas generated from Rust types; strict deserialization; size bounds; stub and catalog snapshots updated and reviewed.
- [ ] Mutating tools accept derived/required idempotency keys; duplicate calls are harmless (tested).
- [ ] Permission-catalog entry, authz-matrix row, tenant-isolation coverage, journal/audit fields verified.
- [ ] Description reviewed (plain text, no prompt-like content); output filters configured for sensitivity.
- [ ] Included in tool groups intentionally; default visibility is deny.

### 19.2 Release checklist

- [ ] Locked build, SBOM, `cargo deny/audit/vet` green; interpreter/wasmtime/rmcp versions pinned and reviewed.
- [ ] Protocol conformance, sandbox corpus (S1/S2), policy/authz, tenant isolation, journal/replay and crash drills green.
- [ ] Benchmark harness: token savings recorded and pass rate ≥ direct mode.
- [ ] Kill switches and direct-mode fallback verified; canary/shadow plan ready; runbooks current.
- [ ] Audit completeness check (every execution/call recorded); evidence bundle attached.

### 19.3 Architecture acceptance checklist

- [ ] Workspace crates follow the hexagon; `codemode` is a slice with its own schema and permissions; slices expose tools only via `adapters-mcp` providers.
- [ ] Dependency rules enforced (deny/metadata script); `#![forbid(unsafe_code)]` except `sandbox-os`.
- [ ] Meta-tools only under Code Mode; hybrid/direct policies per tenant/client/model.
- [ ] Runtime behind `ScriptRuntimePort` with S1 and S2 adapters; limits enforced at VM and process levels; fresh state per execution.
- [ ] Policy: visibility, per-call checks, auto-execute allowlists, plan-hash approvals with MRTR/elicitation.
- [ ] Journal + derived idempotency + replay; Tasks extension for long runs.
- [ ] OAuth 2.1 protected-resource behavior, no token passthrough, virtual keys with owner/expiry.
- [ ] Upstream pinning, curated descriptions, SSRF-safe client, per-tenant credentials in bindings.
- [ ] Observability and cost per execution; audit append-only; token benchmark in CI.
- [ ] Deployment modes `mcp-gateway` and `sandbox-worker` with kill switches and capacity controls.

---

## Appendix A — Meta-tool contracts (JSON Schema sketches)

```json
{ "name": "search_tools", "description": "Find tools by keyword or namespace. Returns summaries only.",
  "inputSchema": { "type": "object", "additionalProperties": false,
    "properties": { "query": {"type":"string","maxLength":200}, "namespace": {"type":"string"}, "limit": {"type":"integer","minimum":1,"maximum":50}, "cursor": {"type":"string"} } },
  "annotations": { "readOnlyHint": true } }

{ "name": "read_tool_file", "description": "Return generated Starlark stubs for a namespace or tool.",
  "inputSchema": { "type": "object", "additionalProperties": false, "required": ["target"],
    "properties": { "target": {"type":"string"}, "detail": {"enum":["signature","docs"]} } },
  "annotations": { "readOnlyHint": true } }

{ "name": "execute_tool_code", "description": "Run a Starlark script (def main(inputs)) against authorized tools.",
  "inputSchema": { "type": "object", "additionalProperties": false, "required": ["source"],
    "properties": { "source": {"type":"string","maxLength":20000}, "inputs": {"type":"object"},
      "mode": {"enum":["dry_run","run"], "default":"dry_run"},
      "approval": {"type":"object","properties":{"plan_sha256":{"type":"string"},"token":{"type":"string"}}},
      "limits": {"type":"object","properties":{"timeout_ms":{"type":"integer"},"max_calls":{"type":"integer"}}} } },
  "annotations": { "readOnlyHint": false, "destructiveHint": true, "idempotentHint": false, "openWorldHint": false } }
```

Result envelope (structured content): `{ "result": …, "logs": [], "usage": { "ticks": 0, "wall_ms": 0, "calls": 0, "bytes": 0, "cost_micros": 0 }, "plan": { "plan_sha256": "…", "calls": [ … ] }, "error": { "code": "POLICY_DENIED", "message": "…", "requiredPermission": "…", "correlationId": "…" } }`.

## Appendix B — `ToolSpec`, registry and a slice provider (sketch)

```rust
// mcp-contracts
pub struct ToolSpec {
    pub name: ToolName, pub namespace: Namespace, pub summary: &'static str, pub description: &'static str,
    pub input_schema: schemars::Schema, pub output_schema: schemars::Schema,
    pub required_permission: Permission, pub effect_class: EffectClass, pub idempotency: IdempotencyMode,
    pub sensitivity: Sensitivity, pub untrusted_output: bool, pub timeout: Duration, pub cost: CostClass,
}

// slices/funnels/adapters-mcp
#[derive(serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct MoveStageArgs { lead_id: Uuid, stage: Stage, expected_version: u64 }

struct MoveStageTool { use_case: Arc<MoveLeadStage> }
#[async_trait::async_trait]
impl ToolHandler for MoveStageTool {
    async fn call(&self, ctx: &RequestContext, args: serde_json::Value) -> ToolOutcome {
        let a: MoveStageArgs = match serde_json::from_value(args) { Ok(a) => a, Err(e) => return ToolOutcome::invalid(e) };
        match self.use_case.execute(ctx, MoveLeadStageCmd::from(a, ctx.idempotency_key())).await {   // authz inside the use case
            Outcome::Ok(l)        => ToolOutcome::ok(LeadDto::from(l)),
            Outcome::Forbidden(p) => ToolOutcome::forbidden(p),
            Outcome::NotFound     => ToolOutcome::not_found(),
            Outcome::Conflict(r)  => ToolOutcome::conflict(r),
            other                 => ToolOutcome::from_outcome(other),
        }
    }
}

pub struct FunnelsMcp { /* use cases */ }
impl ToolProvider for FunnelsMcp {
    fn register(&self, reg: &mut ToolRegistry) {
        reg.add(ToolSpec { name: "funnels_leads_move_stage".into(), namespace: "funnels".into(),
            summary: "Move a lead to another stage.", description: "…reviewed plain text…",
            input_schema: schema_for::<MoveStageArgs>(), output_schema: schema_for::<LeadDto>(),
            required_permission: Permission::FUNNELS_LEADS_UPDATE, effect_class: EffectClass::WriteIdempotent,
            idempotency: IdempotencyMode::Derived, sensitivity: Sensitivity::Confidential, untrusted_output: false,
            timeout: Duration::from_secs(5), cost: CostClass::None },
            Arc::new(MoveStageTool { use_case: self.move_stage.clone() }));
    }
}
```

## Appendix C — Starlark runtime adapter inside `sandbox-worker` (sketch; verify crate APIs for your `starlark` version)

```rust
fn run_script(req: ScriptRequest, host: HostBridge) -> Result<ScriptOutcome, RuntimeError> {
    let ast = AstModule::parse("script.star", req.source, &dialect_no_load())?;          // no load(), conservative dialect
    let globals = GlobalsBuilder::standard()
        .with(|b| bind_helpers(b))                                                       // unwrap/fail/log/chunk/parallel/clock
        .with(|b| bind_tools(b, &req.bindings))                                          // ONLY granted namespaces/functions
        .build();
    let module = Module::new();
    let mut eval = Evaluator::new(&module);
    eval.extra = Some(&host);                                                            // each tool call → host RPC (authz, journal, meter)
    apply_vm_limits(&mut eval, &req.limits);                                             // ticks/heap/stack where supported; watchdog kills otherwise
    eval.eval_module(ast, &globals)?;
    let main = module.get("main").ok_or(RuntimeError::NoMain)?;
    let out = eval.eval_function(main, &[to_starlark(&module, req.inputs)], &[])?;
    Ok(ScriptOutcome::from(out, host.take_logs(), host.usage()))
}
// Process-level protections (landlock/seccomp/rlimits/no network) are applied BEFORE reading the first frame, by sandbox-os.
```

## Appendix D — Wasm runtime limits (S2 sketch; verify wasmtime APIs)

```rust
let mut cfg = wasmtime::Config::new();
cfg.consume_fuel(true).epoch_interruption(true);
let engine = wasmtime::Engine::new(&cfg)?;
let mut store = wasmtime::Store::new(&engine, StoreState::new(limits.memory_bytes));   // fresh store per execution
store.limiter(|s| &mut s.limiter);                                                      // ResourceLimiter: memory/table caps
store.set_fuel(limits.fuel)?;
store.set_epoch_deadline(1);
let watchdog = Watchdog::arm(&engine, limits.wall);                                     // per-run thread bumps the epoch at the deadline
// Linker defines ONLY the host-call import; no WASI preopens, env, sockets, clocks.
// Traps: OutOfFuel → FuelExhausted, Interrupt → Timeout, memory OOB/limit → MemoryLimit.
```

## Appendix E — Journal and audit schema (Postgres; RLS on `tenant_id`)

```sql
CREATE SCHEMA codemode;
CREATE TABLE codemode.executions (
  id uuid PRIMARY KEY, tenant_id uuid NOT NULL, principal_id text NOT NULL, key_id uuid,
  client text, model text, parent_request_id text, traceparent text,
  script_sha256 bytea NOT NULL, plan_sha256 bytea, mode text NOT NULL, state text NOT NULL,
  started_at timestamptz NOT NULL DEFAULT now(), finished_at timestamptz,
  ticks bigint, wall_ms integer, peak_mem_bytes bigint, bytes_in bigint, bytes_out bigint, cost_micros bigint,
  outcome text, limit_hit text, version integer NOT NULL DEFAULT 1);
CREATE TABLE codemode.calls (
  execution_id uuid NOT NULL REFERENCES codemode.executions(id), seq integer NOT NULL, tenant_id uuid NOT NULL,
  tool text NOT NULL, effect_class text NOT NULL, args_sha256 bytea NOT NULL, args_redacted jsonb,
  result_sha256 bytea, result_bytes integer, status text NOT NULL, error_code text, idempotency_key text,
  upstream text, started_at timestamptz NOT NULL, finished_at timestamptz, cost_micros bigint,
  PRIMARY KEY (execution_id, seq));
CREATE UNIQUE INDEX calls_idem ON codemode.calls (tenant_id, idempotency_key) WHERE idempotency_key IS NOT NULL;
ALTER TABLE codemode.executions ENABLE ROW LEVEL SECURITY;  ALTER TABLE codemode.executions FORCE ROW LEVEL SECURITY;
ALTER TABLE codemode.calls ENABLE ROW LEVEL SECURITY;       ALTER TABLE codemode.calls FORCE ROW LEVEL SECURITY;
-- policies: USING (tenant_id = current_setting('app.tenant_id')::uuid) WITH CHECK (same)
```

## Appendix F — Plan-hash approval sequence

```text
client → execute_tool_code(mode=dry_run, source)                 gateway: parse, static analysis (advisory), run with mutating bindings stubbed
gateway → { plan: { plan_sha256, calls[…] }, requiresApproval: true }          (InputRequired / approval request)
human   → approves plan_sha256 (identity, expiry, single use)  →  approval token
client → execute_tool_code(mode=run, source, approval={plan_sha256, token})
gateway: verify token ↔ principal ↔ plan hash ↔ script hash; start execution; per call: policy re-check vs approved set; journal; derived idempotency keys
         any deviation (new tool, higher count, changed source) → fail closed, audit, request new approval
```

## Appendix G — Governance configuration (TOML sketch)

```toml
[code_mode]
default = "hybrid"                       # off | hybrid | on
model_allowlist = ["<approved-models>"]
hot_tools = ["funnels_leads_get", "funnels_leads_list"]

[[tool_group]]
name = "crm-readonly"
tools = ["funnels_leads_get", "funnels_leads_list", "projects_runs_list"]

[[virtual_key]]
id = "vk_ops_01"            # secret stored hashed; shown once
owner = "ops@heimdall.example"
expires = "2027-02-01"
permissions = ["funnels.leads.read", "projects.runs.read"]
tool_groups = ["crm-readonly"]
auto_execute = ["funnels_leads_get", "funnels_leads_list"]
limits = { max_calls = 100, timeout_ms = 15000, daily_cost_micros = 5_000_000 }
allowed_clients = ["claude-code"]
```

## Appendix H — Gateway wiring with rmcp and axum (sketch; verify rmcp APIs for the version you pin)

```rust
let registry = ToolRegistry::build(&[&funnels_provider, &projects_provider, /* … */])?;
let catalog  = Arc::new(CatalogService::new(registry, stub_generator, search_index));
let policy   = Arc::new(PolicyEngine::new(groups, keys, effect_defaults));
let runtime  = Arc::new(StarlarkWorkerRuntime::pool(worker_cfg));            // or WasmRuntime
let app_svc  = Arc::new(CodeModeService::new(catalog, policy, runtime, journal, invoker, audit, cost));

let mcp = rmcp_streamable_http_server(McpHandler::new(app_svc.clone()))        // meta-tools, tasks, MRTR; stateless mode
              .with_header_checks(HeaderBodyMatcher::strict());               // Mcp-Method / Mcp-Name must match the body

let router = axum::Router::new()
    .route_service("/api/v1/app/mcp", mcp.clone())
    .route_service("/api/v1/admin/tenants/:tenant_id/mcp", mcp)
    .layer(tower::ServiceBuilder::new()
        .layer(OriginValidation::strict()).layer(AuthLayer::oauth_resource(idp)).layer(RateLimitLayer::redis(limits))
        .layer(CorrelationLayer).layer(TraceLayer::new_for_http()));
```

## Appendix I — Benchmark report template

```markdown
# Code Mode benchmark (release <x>)
Model/harness: <exact pair> · Catalogs: 100 / 250 / 500 tools · Tasks: <suite id> (N=<…>)
| Catalog | Mode | Input tokens | Output tokens | Rounds | Cost | Latency p50/p95 | Pass rate |
Direct vs Code Mode deltas; accuracy gate: PASS/FAIL; notes on failures (limit hits, policy denials, model errors).
```

## Appendix J — Support matrix template

```markdown
# Support matrix (per release)
| Item | Value |
| MCP spec | 2026-07-28 (primary) · 2025-11-25 compatibility until <date> |
| Rust | <stable> · edition 2024 · toolchain pinned |
| rmcp | <version> (pinned; status: <tier/beta>) |
| Interpreter | starlark <version> · dialect: <settings> |
| Wasm runtime | wasmtime <version> · fuel/epoch/memory limits |
| Sandbox | S1 Linux (landlock/seccomp/cgroups) · S2 Wasm · S3 <microVM> |
| Datastores | PostgreSQL <N> (RLS) · Redis/Dragonfly <N> |
| Clients validated | Claude Code <version>, <others> |
```
