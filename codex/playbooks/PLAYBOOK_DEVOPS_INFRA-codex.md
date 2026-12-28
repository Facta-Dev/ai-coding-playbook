---
id: DEVOPS_INFRA
version: 1.0.0
status: active
last_reviewed: 2026-11-19
review_cadence_days: 30
owner: backend-platform + security
depends_on: [MASTER, BACKEND, SECURITY, TESTS, AUDIT, CLAUDE_CODE]
---

# PLAYBOOK_DEVOPS_INFRA-codex.md — Platform and infrastructure: landing zone, IaC, Kubernetes baseline, data services, observability, DR

<!-- Generated from PLAYBOOK_DEVOPS_INFRA.md by generate-playbooks-codex.py. -->

> **Codex CLI** · [Catalog](../README-codex.md) · [Shared source](../../PLAYBOOK_DEVOPS_INFRA.md)
>
> Use `codex-ollama` or `codex-openai`. Route `infra/**`, `**/*.tf`, `**/Dockerfile*`, `docs/adr/**` through `$recon` and record the applicable checks in `$spec-verify`.

Operating contract for the **platform layer** every Heimdall deliverable runs on:
cloud accounts and identity, infrastructure as code, the Kubernetes baseline
("Docker + Kubernetes as the minimum"), data services (Postgres, Redis/Dragonfly,
object storage, vector search), networking and edge, observability, reliability and
disaster recovery, cost control, and the isolated pools needed for sandboxed
workloads (MCP Code Mode).

It is the platform contract consumed by the backend stack playbooks (workloads),
the client playbooks (edge hosting) and
[`PLAYBOOK_MCP_CODE_MODE_RUST-codex.md`](PLAYBOOK_MCP_CODE_MODE_RUST-codex.md) (gateway and
sandbox pools). Its requirements come from `PLAYBOOK_BACKEND-codex.md` (deployment modes,
Dragonfly/Redis coordination, per-slice schemas), `PLAYBOOK_SECURITY-codex.md` §10–§14
(batch/queue security, infrastructure, secrets, logging) and `PLAYBOOK_AUDIT-codex.md`
(evidence, operational controls, DR testing).

The rules that carry the whole file:

1. **Everything is code in Git** (OpenTofu/Terraform, Kubernetes manifests, policies,
   dashboards, alerts); the console is read-only in production.
2. **Cloud-agnostic contracts, cloud-specific modules.** The workload contract
   (OCI image, Kubernetes API, Postgres wire protocol, Redis protocol, S3-compatible
   storage, OIDC) is stable; each cloud has one module set that implements it.
3. **Least privilege by identity, not by network location.** Workload identity for pods,
   OIDC for CI, per-slice database roles, no shared admin credentials.
4. **Default deny** for network, admission, egress and permissions; allow lists are reviewed code.
5. **Data stores are managed or operator-run with tested backups.** A backup that has not
   been restored in a drill does not exist.
6. **Observability and audit are platform features**, provisioned with the cluster, not retrofitted.
7. **Isolation tiers for untrusted workloads** (sandbox pools, separate node groups,
   strong runtime isolation) are first-class, not an afterthought.
8. **Cost is a design input** (tags, budgets, autoscaling floors, ephemeral previews with TTL).
9. **Upgrade on a cadence.** Kubernetes, node images, base images and add-ons are upgraded
   continuously; unsupported versions are incidents.

> Verification note (as of 2026-11-19). **Kubernetes 1.36** (April 2026) is the latest minor
> I verified (user namespaces graduated to GA in 1.36). **Ingress NGINX was retired on
> 2026-03-24**: new and existing clusters should move to **Gateway API** (v1.5 shipped in
> March 2026; `ingress2gateway` reached 1.0 for migrations). The Kubernetes community
> also introduced an **Agent Sandbox** project for running agent workloads **(verify
> maturity)**. Version numbers for add-ons (Argo CD, Flux, Kyverno, KEDA, cert-manager,
> External Secrets, Karpenter, Envoy Gateway, Cilium, OpenTelemetry) change quickly: pin and
> verify at adoption. Thresholds are starting points to calibrate.

---

## 1. Decisions up front (record each as an ADR)

| # | Decision | Recommendation | Rationale / alternatives |
|---|---|---|---|
| D1 | Cloud strategy | **One primary cloud** (AWS, GCP, Azure or DigitalOcean) with portable workload contracts; multi-cloud only by ADR | Avoid lowest-common-denominator platform tax |
| D2 | IaC | **OpenTofu or Terraform** with versioned modules, remote encrypted state, plan/apply pipelines | Section 4 |
| D3 | Orchestration | **Managed Kubernetes** (EKS/GKE/AKS/DOKS) as the minimum production substrate; **Docker Compose** only for local/dev; managed container platforms (Cloud Run/ECS Fargate/App Runner/App Platform) for low-ops services by ADR | `DEVOPS_BACKEND` |
| D4 | Ingress | **Gateway API** with a conformant controller (cloud-managed, Envoy Gateway, Cilium, Istio or NGINX Gateway Fabric); **no Ingress NGINX** | Retired March 2026 |
| D5 | GitOps | **Argo CD or Flux** reconciles cluster state from Git; progressive delivery via Argo Rollouts/Flagger or Gateway API traffic splitting | Section 5 |
| D6 | Admission policy | **Kyverno or OPA Gatekeeper** enforcing Pod Security `restricted`, signed images, resource requests, no `latest` | Section 5.3 |
| D7 | Secrets | Cloud secret manager + **External Secrets Operator** (or Secrets Store CSI driver) + KMS envelope keys; no secrets in Git | Section 3.3 |
| D8 | Registry | Private OCI registry with **tag immutability**, retention, vulnerability scanning, signature storage | `DEVOPS` §5 |
| D9 | Data | **Managed PostgreSQL** (HA, PITR, pgvector), **managed Redis-compatible/Dragonfly**, S3-compatible object storage; operator-run only by ADR | Section 6 |
| D10 | Observability | **OpenTelemetry Collector** → metrics (Prometheus-compatible), logs (Loki-compatible), traces (Tempo/Jaeger-compatible), Grafana; vendor backends allowed behind OTLP | Section 8 |
| D11 | Edge | CDN + WAF + DDoS in front of public endpoints; private endpoints for data stores | Section 7 |
| D12 | DR | Tiered RPO/RTO; multi-AZ by default; multi-region for tier-1 by ADR; restore drills on a schedule | Section 9 |
| D13 | Policy as code | **Conftest/OPA, Checkov/Trivy config, tfsec-class** in CI for IaC and manifests | Section 4.4 |
| D14 | Runtime isolation | Sandbox node pools with **gVisor/Kata-class RuntimeClass** for untrusted code | Section 10 |
| D15 | Cost | Mandatory tags, budgets and alerts, autoscaling floors, TTL on ephemeral environments | Section 11 |
| D16 | **Deployment shape (the standard)** | **Cloudflare Tunnel → docker-compose (Nginx edge → backend and/or frontend)** on one host is the base production shape; GitHub Actions builds and deploys; managed Kubernetes (Section 2 T1+) and Terraform-managed landing zones are add-ons scaled into by ADR | Section 2.1, Appendix G |

---

## 2. Infrastructure tiers (what is the minimum)

| Tier | Substrate | Use | Minimum controls |
|---|---|---|---|
| **T0 Local/dev** | Docker Compose (api, worker, Postgres, Redis/Dragonfly, mock IdP, MinIO) | Developer machines, CI integration tests | Synthetic data, pinned images, no real secrets |
| **T1 Minimum production** | **One managed Kubernetes cluster** (≥ 3 nodes across ≥ 2 AZs), managed Postgres (HA), managed Redis, object storage, CDN/WAF | Early production | Everything in sections 3–9 at "baseline" level, daily backups + PITR, one restore drill per quarter |
| **T2 Standard production** | T1 + separate staging cluster/account, autoscaling, dedicated node pools (general, workers, sandbox), SLOs and on-call | Growing multi-tenant product | Policy admission, signed images, progressive delivery, DR runbooks |
| **T3 High availability** | Multi-region active/passive or active/active for tier-1 services | Contractual availability/regulatory needs | Tested regional failover, data replication strategy, global traffic management |

A **minimum viable production** (T1) is: one cluster, Gateway API, GitOps, signed-image admission, default-deny NetworkPolicy, managed Postgres/Redis with backups, OTel collector, alerting with on-call, IaC for all of it.

### 2.1 The standard deploy shape — single host, Cloudflare Tunnel + docker-compose (D16)

The **base production shape** is one host, no open inbound ports:

```
internet → Cloudflare edge (TLS, WAF, cache) → cloudflared tunnel
         → docker-compose: Nginx edge → backend and/or frontend containers
                    (+ managed Postgres/Redis or compose services)
```

- **GitHub Actions is the deploy vehicle**: build and push images to the OCI
  registry (§ D8 tag immutability), then deploy over the host runner (or SSH)
  with `docker compose pull && docker compose up -d` — never `--build` in
  production; the compose file pins image **digests**.
- **Nginx is the edge in the compose**: static frontend bundle baked into the
  image (the `PLAYBOOK_DEVOPS_FRONTEND-codex.md` §4.1 portable contract binds:
  immutable hashed assets, no-cache entrypoints, security headers),
  `proxy_pass` to the backend; one tunnel hostname per public service.
- **Secrets** come from the host environment file with least-privilege values
  (§3.3 posture), not from Git; **backups** for the data services run on the
  same schedule §6/§9 require (daily + PITR where the engine offers it).
- **Scale-ups are add-ons by ADR**: managed Kubernetes (T1) when the contract
  needs pooled workers/admission policy; Terraform-managed landing zone
  (§4) when the host count grows; both re-use the same GitHub Actions
  pipeline shape.
- **Limits, stated honestly**: single host = single failure domain (§9 DR for
  tier-1 workloads still demands the T1+ tier); autoscaling is vertical
  (restart policies, not HPA); WAF/cache lives at the Cloudflare edge.

---

## 3. Landing zone, identity and secrets

### 3.1 Accounts, projects and boundaries

* **Separate cloud accounts/projects/subscriptions** for `prod`, `staging`, `dev/preview`, `shared-services` (registry, CI runners, observability), `security/audit` (log archive, break-glass) and `sandbox` (untrusted workloads) as tier requires.
* Organization-level guardrails (SCPs/org policies): deny public data stores, deny unencrypted storage, restrict regions, require tags, deny disabling audit logs.
* Networks: one VPC/VNet per environment; private subnets for workloads and data; no public IPs on nodes or databases; separate subnets for sandbox pools.

### 3.2 Identity

| Actor | Mechanism |
|---|---|
| CI/CD | OIDC federation to roles scoped to repo + environment (no stored cloud keys) |
| Pods | **Workload identity** (IRSA/EKS Pod Identity, GKE Workload Identity, AKS Workload Identity) per ServiceAccount; one identity per workload, least privilege |
| Humans | SSO + MFA; **time-bound elevation** (JIT) for production access; read-only by default; break-glass accounts sealed and alarmed |
| Machines/agents | Registered identities with owner/scope/expiry (`MASTER` §4.14) |
| Databases | **Per-slice roles** (`PLAYBOOK_BACKEND` §3): runtime role per slice, separate migration role, no superuser in apps, `BYPASSRLS` never |

### 3.3 Secrets and keys

* Secrets live in the cloud secret manager; **External Secrets** (or CSI) sync into namespaces; apps read env/files; rotation automated where the store supports it (DB credentials, API keys) and alarmed where it doesn't.
* **KMS** keys per environment and data class; envelope encryption for application-level secrets (tenant provider keys); key rotation policy; separate keys for signing vs encryption; deletion protection.
* Sealed/encrypted-in-Git approaches (SOPS/Sealed Secrets) only for bootstrap material, by ADR.
* Tenant provider keys never reach clients or logs (`SECURITY` §8, §13).

### 3.4 Audit

Cloud audit logs, Kubernetes API audit logs, registry and secret-manager access logs, IAM changes and break-glass use are shipped to the **security/audit account** (append-only, immutable retention) and alarmed on anomalies.

---

## 4. Infrastructure as code

### 4.1 Repository layout

```text
infra/
├── modules/                 # reusable: network, cluster, nodepools, postgres, redis, object-store, registry, dns-edge, iam-workload, observability, sandbox-pool
├── live/
│   ├── shared-services/  security/  dev/  staging/  prod/  sandbox/      # one root per account/env: backend config + module calls
│   └── global/ (dns, org policies)
├── policies/                # OPA/Conftest, Checkov custom checks, Kyverno policies
├── gitops/                  # cluster add-ons and app-of-apps (Argo CD/Flux), Kustomize bases/overlays
└── docs/{adr,runbooks,dr}
```

### 4.2 Pipeline for infrastructure

`fmt/validate → policy checks → plan (read-only credentials) → human review of plan → apply (protected environment, scoped credentials) → drift detection (scheduled plan) → evidence`.

* **Plans are artifacts** attached to the PR; applies run only from `main` via the pipeline; production applies need approval from infra owners and, for security-boundary changes, security.
* **State**: remote, encrypted, versioned, locked; separate state per root; access limited to the pipeline identity; no secrets in state where avoidable (use references).
* **Modules** are versioned and pinned; changes follow the same PR/test discipline (Terratest/OpenTofu test, ephemeral environment applies for module PRs).
* **Drift detection** nightly; drift opens an issue and pages when it affects security controls.

### 4.3 Conventions

Naming scheme `<org>-<env>-<region>-<service>`; mandatory tags `env`, `service`, `slice`, `owner`, `cost-center`, `data-class`, `managed-by=iac`; data-class tags drive policy (encryption, retention, backup tier).

### 4.4 Policy as code (blocking)

| Check | Examples |
|---|---|
| Security | No public buckets/DBs, encryption at rest/in transit, no wildcard IAM, no open security groups, logging enabled |
| Kubernetes manifests | Pod Security `restricted`, resource requests/limits, non-root, read-only root FS, no `hostPath`/`privileged`, probes, `latest` forbidden, signed images |
| Cost/governance | Tags present, instance families allowed, budget limits on previews |
| Compliance | Retention on logs, backup configuration present, DR tier labels |

---

## 5. Kubernetes platform baseline

### 5.1 Cluster lifecycle

* **Version policy**: run a supported minor (stay within the cloud provider's standard-support window, typically the latest three minors) **(verify per provider)**; upgrade at least every ~6 months; test upgrades in staging first; node images/OS patched monthly or on critical advisories; pin add-on versions.
* **Node pools**: `general` (stateless workloads), `workers` (batch/queues; spot/preemptible allowed with disruption tolerance), `sandbox` (isolated, tainted, dedicated), optional `system` for add-ons; autoscaling with floors and ceilings.
* **Multi-AZ**: ≥ 3 nodes across ≥ 2 AZs; topology spread constraints and PodDisruptionBudgets on every replicated workload.
* **Private control-plane access** (or authorized networks); no public node IPs; audit logging on.

### 5.2 Core add-ons (managed by GitOps)

| Add-on | Purpose |
|---|---|
| **Gateway API controller** (+ cert-manager, external-dns) | North-south routing, TLS, traffic splitting for canaries, header-based routing (e.g., `Mcp-*`) |
| **CNI with NetworkPolicy** (Cilium/Calico/cloud) | Default-deny segmentation, optional L7/FQDN egress policy |
| **Admission/policy engine** (Kyverno/Gatekeeper) | Section 5.3 policies |
| **External Secrets / CSI driver** | Secret delivery |
| **Metrics server + KEDA** (+ cluster autoscaler/Karpenter) | HPA on CPU/memory; **KEDA on queue depth** (Redis Streams/Kafka) for workers |
| **OpenTelemetry Collector**, Prometheus-compatible agent, log shipper | Observability pipeline |
| **Argo CD / Flux** (+ Argo Rollouts/Flagger) | GitOps and progressive delivery |
| **Velero or cloud-native backup** | Cluster state and PV backups |
| **Runtime security** (Falco/Tetragon-class) | Detection of anomalous syscalls/behaviors |

### 5.3 Mandatory admission policies

| Policy | Rule |
|---|---|
| Pod Security | Namespaces enforce **`restricted`**: non-root, no privilege escalation, drop all capabilities, seccomp `RuntimeDefault`, read-only root FS where possible |
| Signed images | Only images from the approved registry, **signature + provenance verified** against the CI identity (`DEVOPS` §5.3), by digest |
| No mutable tags | Deny `latest` and tag-only references in production |
| Resources | Requests and limits required; LimitRange/ResourceQuota per namespace |
| Network | Default-deny NetworkPolicy generated per namespace; explicit allows reviewed |
| Service accounts | One per workload; automount token disabled unless needed |
| Host access | Deny `hostNetwork`, `hostPID`, `hostPath`, privileged, unsafe sysctls |
| Probes and shutdown | Readiness/liveness/startup probes and `terminationGracePeriodSeconds` required for services |
| User namespaces | Enable for pods where supported (GA in 1.36, **verify per distribution**) to reduce container-escape blast radius |

### 5.4 Tenancy and namespaces

Namespace per **deployable per environment** (`api`, `worker`, `realtime`, `mcp-gateway`, `sandbox`), not per slice, unless a slice is extracted; ResourceQuotas and NetworkPolicies per namespace; **preview environments** get ephemeral namespaces with TTL and synthetic seed data.

### 5.5 Ingress migration

If any cluster still runs Ingress NGINX: freeze new Ingress resources, convert with `ingress2gateway`, run both paths in parallel, cut over by DNS/weights, remove the controller. Treat it as a security remediation with an owner and deadline.

---

## 6. Data services

### 6.1 PostgreSQL

* **Managed HA** (multi-AZ), **PITR** (point-in-time recovery) with retention per data class, automated minor-version patching in maintenance windows, major upgrades planned with blue/green or logical replication.
* Extensions: `pgvector` (vector search per `BACKEND` §3.3), `pg_stat_statements`; connection pooling (PgBouncer/managed pooler) sized to workloads (virtual-thread/async runtimes make **pool size the real concurrency limit**).
* **Per-slice schemas and roles** provisioned by IaC; RLS policies applied by migrations (`BACKEND` §3.1); migrations run only in the `migrate` job with a DDL role.
* Read replicas for reporting/read models; no application access with superuser; TLS required; private endpoints only.
* Backups: automated snapshots + PITR, **cross-region copies** for tier-1, encrypted with KMS, **restore drills quarterly** with measured RTO.

### 6.2 Redis/Dragonfly

Managed or operator-run with TLS, **ACL users per slice** restricted to key prefixes and commands, persistence/replication configured to the data's loss tolerance, eviction policy explicit (`noeviction` for queues/locks), private network only; **the database remains the truth** (`BACKEND` §5, `SECURITY` §10): losing Redis may delay or repeat work, never corrupt state.

### 6.3 Object storage and artifacts

S3-compatible buckets: private by default, encryption, versioning, lifecycle rules, access via workload identity; separate buckets for user artifacts, exports, backups, build artifacts; signed URLs for downloads; malware scanning for user uploads.

### 6.4 Vector and search engines

`pgvector` default; dedicated engines (Qdrant/Weaviate/Milvus/OpenSearch) by ADR with the same controls (private networking, auth, per-tenant isolation, backup/restore, upgrade policy).

### 6.5 Messaging

Redis Streams by default; Kafka/NATS/managed queues by ADR; per-topic ACLs, DLQs, retention, monitoring of lag and age (`BACKEND` §5).

---

## 7. Networking and edge

* **Edge**: CDN + WAF (managed rules, rate limits, bot controls) + DDoS protection in front of public hostnames; TLS 1.2+ (prefer 1.3), HSTS, certificate automation, DNS as code with low-TTL change procedures.
* **Segmentation**: public edge → gateway → private services → private data; east-west default-deny; **egress control**: NAT with allowlists or egress proxy/FQDN policies; workers that call providers (Apify, telephony, LLMs) egress only to approved hosts; the sandbox pool has **no egress** (`MCP_CODE_MODE_RUST` §5.5).
* **mTLS** between services by mesh or application-level identity where required by risk; otherwise rely on NetworkPolicy + workload identity.
* **Long-lived connections** (SSE/WebSocket): load balancer idle timeouts above the server heartbeat, connection draining on rollout, per-client limits, sticky routing not required for stateless protocols (`MCP` 2026-07-28), regional affinity for latency.
* **Header-aware routing** at the gateway for MCP (`Mcp-Method`, `Mcp-Name`) and rate limits per key/tenant.

---

## 8. Observability stack

| Signal | Pipeline |
|---|---|
| **Traces** | SDKs/OTel auto-instrumentation → OTel Collector (agent + gateway) → trace backend; `traceparent` + `X-Correlation-Id` end to end (invariant I-9) |
| **Metrics** | OTel/Prometheus scraping → long-term store → Grafana; per-slice RED metrics, USE for nodes/DBs/queues, SLO burn rates |
| **Logs** | JSON logs → collector with **PII/secret redaction processors** → log store; retention per class; immutable archive for security logs |
| **Profiles** | Continuous profiling optional (pprof/JFR/py-spy via agents) |
| **Synthetic/RUM** | Synthetic probes for critical journeys; web vitals/RUM for frontends; client crash/ANR dashboards |
| **Alerting** | Alertmanager-style routing by ownership; SLO-based paging (multi-window burn rate); runbook links; severity matrix |

Provision dashboards and alerts **as code** per slice at slice creation; collectors enforce cardinality limits and sampling; release markers annotate dashboards (`DEVOPS` §7). Observability costs are budgeted (sampling, retention tiers).

---

## 9. Reliability and disaster recovery

### 9.1 Tiering

| Tier | Examples | RPO / RTO targets (starting points) |
|---|---|---|
| **Tier 1** | Auth/identity, API gateway, core slices, MCP gateway | RPO ≤ 5 min / RTO ≤ 1 h (multi-AZ + cross-region backups; multi-region by ADR) |
| **Tier 2** | Workers, enrichment, realtime | RPO ≤ 1 h / RTO ≤ 4 h |
| **Tier 3** | Reporting, internal tools, previews | RPO ≤ 24 h / RTO ≤ 24 h |

### 9.2 Practices

* **Backups** for Postgres (PITR), object storage (versioning + replication), cluster state (Velero/GitOps) and secrets metadata; restore procedures scripted and **rehearsed quarterly** in an isolated account; results recorded as evidence.
* **Game days/chaos**: node/AZ failure, Redis loss (must not corrupt), provider outage (429/5xx), DB failover, certificate expiry, region impairment for tier-1.
* **Capacity**: load tests per slice in staging against production-shaped data; autoscaling floors set from measured baselines; queue-depth scaling validated.
* **Incident process**: on-call rotation, severity matrix, comms templates, blameless postmortems, action items tracked to closure; DR runbooks versioned in `infra/docs/dr`.
* **Dependency failure policy**: circuit breakers and degraded modes are tested (not just configured).

---

## 10. Isolated pools for untrusted workloads

For sandboxed code execution (`MCP_CODE_MODE_RUST` §5), headless browsers or any user-influenced code:

| Control | Requirement |
|---|---|
| Node pool | Dedicated `sandbox` pool with taints/tolerations; no shared nodes with data-plane workloads; separate subnet/security group |
| Runtime isolation | **`RuntimeClass` with gVisor/Kata/Firecracker-class isolation** for high-risk tenants; hardened containers (seccomp/landlock, non-root, read-only FS) for the default tier |
| Network | **No egress**, no access to metadata endpoints or the cluster API; ingress only from the gateway over a restricted port/socket |
| Identity | No workload identity, no secrets mounted; execution requests carry only what is needed |
| Resources | CPU/memory/ephemeral-storage limits, PID limits, short TTL pods (one execution per pod or strict reset), autoscaling on queue depth with ceilings |
| Detection | Runtime security rules for unexpected syscalls/network; kill-and-quarantine on anomalies |
| Lifecycle | Node image rotation frequent; pods recycled after N executions |

The Kubernetes **Agent Sandbox** work and similar projects may provide primitives for per-agent isolation; evaluate by ADR **(verify maturity)**.

---

## 11. Cost management (FinOps)

* Mandatory tags and cost allocation by `service`, `slice`, `env`, `tenant` (where metering exists); budgets and anomaly alerts per account/namespace.
* Rightsizing reviews monthly; autoscaling floors/ceilings reviewed; **spot/preemptible** for stateless workers with PDBs and retry-safe jobs; scheduled scale-down for non-prod; **TTL on preview environments** (auto-destroy).
* Storage lifecycle policies; log/metric retention tiers; egress cost awareness (CDN, cross-region replication).
* Report **cost per accepted change**, per tenant and per slice in release reviews (`DEVOPS` §9).

---

## 12. Working with Codex CLI and automation

* Agents may **read** plans, drift reports and cost data and **open PRs** for IaC/manifests; they never run `apply`, rotate production secrets, or hold production credentials.
* Skills: `infra-plan-review` (summarize a plan with risks: IAM, network, data, cost), `k8s-policy-check` (run Conftest/Kyverno tests locally), `dr-drill-report` (compile restore-drill evidence); a read-only `incident-diagnosis` flow (`MASTER` §6.3).
* IaC and policy changes use the feature-delivery graph with the **security fan-out review** (`MASTER` §6.1–§6.2) for security-boundary changes; CODEOWNERS require platform + security approval.

---

## 13. Anti-patterns (reject in review)

| Anti-pattern | Why it fails |
|---|---|
| Console changes in production; unmanaged resources | Drift, no audit trail |
| Ingress NGINX (or any unmaintained ingress) for new work | No security fixes after retirement |
| Public databases/buckets; shared admin DB credentials | Data exposure |
| One namespace and flat network for everything | Lateral movement |
| Admission policies in "audit only" forever | No enforcement |
| Secrets in Git, env files, images or Terraform state in plaintext | Credential leakage |
| Untested backups; no restore drills | Backups that don't restore |
| Multi-AZ claims without topology spread/PDBs | Single point of failure in practice |
| Sandbox workloads on general nodes with egress | Escape and exfiltration paths |
| Unpinned add-ons; skipped Kubernetes upgrades | Unsupported, vulnerable clusters |
| Observability without redaction and retention policy | Privacy and cost problems |
| Previews that never die | Cost leak |
| Production applies from laptops | Unreviewed changes |

---

## 14. Definition of done and checklists

### 14.1 New environment/cluster DoD

- [ ] Account/project and network created by IaC with org guardrails; audit logging to the security account.
- [ ] Cluster on a supported version, private access, multi-AZ node pools (`general`, `workers`, optional `sandbox`).
- [ ] Gateway API, cert-manager, external-dns, External Secrets, KEDA/autoscaling, policy engine, OTel pipeline, backup add-on installed via GitOps.
- [ ] Admission policies enforced (restricted, signed images, no `latest`, resources); default-deny NetworkPolicy.
- [ ] Postgres/Redis/object storage provisioned with backups, encryption, private endpoints, per-slice roles.
- [ ] Dashboards, SLOs, alerts, on-call routing and runbooks provisioned as code.
- [ ] Budgets, tags and TTLs configured; DR tier assigned; first restore drill scheduled.

### 14.2 Quarterly checklist

- [ ] Kubernetes/add-on/node image upgrades current; no deprecated APIs.
- [ ] Restore drill executed and evidence stored; RTO/RPO compared with targets.
- [ ] IAM, break-glass, secret rotation and registry retention reviewed.
- [ ] Policy exceptions reviewed and expired; drift report clean.
- [ ] Cost review and rightsizing done; unused resources removed.

### 14.3 Platform acceptance checklist

- [ ] Everything reproducible from Git; no manual production changes; drift detection active.
- [ ] Least-privilege identities (OIDC for CI, workload identity for pods, per-slice DB roles).
- [ ] Default-deny network and admission; signed-image enforcement; egress controls.
- [ ] Observability, audit retention and alerting meet `SECURITY` §14 and `AUDIT` §8.
- [ ] DR tiers documented and exercised; incident process live.
- [ ] Sandbox pool isolation validated before any untrusted workload runs.

---

## Appendix A — Gateway API canary route (sketch)

```yaml
apiVersion: gateway.networking.k8s.io/v1
kind: HTTPRoute
metadata: { name: api, namespace: api }
spec:
  parentRefs: [{ name: public-gw, namespace: gateway }]
  hostnames: ["api.example.com"]
  rules:
    - matches: [{ path: { type: PathPrefix, value: /api/v1/ } }]
      backendRefs:
        - { name: api-stable, port: 8080, weight: 95 }
        - { name: api-canary, port: 8080, weight: 5 }       # progressive delivery adjusts weights; analysis can abort automatically
```

## Appendix B — Default-deny network policy and allow example

```yaml
apiVersion: networking.k8s.io/v1
kind: NetworkPolicy
metadata: { name: default-deny, namespace: api }
spec: { podSelector: {}, policyTypes: [Ingress, Egress] }
---
apiVersion: networking.k8s.io/v1
kind: NetworkPolicy
metadata: { name: api-allow, namespace: api }
spec:
  podSelector: { matchLabels: { app: api } }
  policyTypes: [Ingress, Egress]
  ingress: [{ from: [{ namespaceSelector: { matchLabels: { name: gateway } } }], ports: [{ port: 8080 }] }]
  egress:
    - to: [{ namespaceSelector: { matchLabels: { name: data } } }]     # Postgres / Redis proxies
      ports: [{ port: 5432 }, { port: 6379 }]
    - to: [{ namespaceSelector: { matchLabels: { name: observability } } }]
      ports: [{ port: 4317 }]
```

## Appendix C — Kyverno policy: require signed images from the approved registry (sketch)

```yaml
apiVersion: kyverno.io/v1
kind: ClusterPolicy
metadata: { name: require-signed-images }
spec:
  validationFailureAction: Enforce
  rules:
    - name: verify-cosign-keyless
      match: { any: [{ resources: { kinds: [Pod] } }] }
      verifyImages:
        - imageReferences: ["ghcr.io/heimdall/*"]
          mutateDigest: true
          verifyDigest: true
          attestors:
            - entries: [{ keyless: { issuer: "https://token.actions.githubusercontent.com", subject: "https://github.com/heimdall/*/.github/workflows/release.yml@refs/tags/*", rekor: { url: "https://rekor.sigstore.dev" } } }]
```

A keyless attestor without `rekor.url` is skipped by Kyverno rather than enforced, so the policy must set it. The API group moved to `policies.kyverno.io/v1` in Kyverno 1.20 (verify against the installed version before copying the sketch), and the rule's `match` kind must agree with the path the pattern inspects (`Pod`, not `spec.template.spec`, unless the rule targets the workload object).

## Appendix D — OIDC trust for CI (Terraform sketch, AWS shown; equivalent on GCP/Azure)

DigitalOcean note: there is no workload-identity-federation equivalent today
**(verify before relying on it)** — CI deploys use scoped write-only API or
deploy tokens stored in the CI secrets manager, rotated on schedule, with a
least-privilege project scope. Everything else in this appendix (federated
role assumption, one role per environment) applies to AWS/GCP/Azure.

```hcl
resource "aws_iam_role" "ci_deploy_prod" {
  name = "ci-deploy-prod"
  assume_role_policy = jsonencode({ Version = "2012-10-17", Statement = [{ Effect = "Allow", Action = "sts:AssumeRoleWithWebIdentity",
    Principal = { Federated = aws_iam_openid_connect_provider.github.arn },
    Condition = { StringEquals = { "token.actions.githubusercontent.com:aud" = "sts.amazonaws.com",
                                   "token.actions.githubusercontent.com:sub" = "repo:heimdall/platform:environment:production" } } }] })
}
# Policy attached: only what the release job needs (registry read, GitOps repo write, specific cluster access) — no wildcards.
```

## Appendix E — DR runbook skeleton

```markdown
# DR: <service> (Tier 1)  Owner: <team>  Last drill: <date>  Measured RTO/RPO: <…>
Triggers · Declaration authority · Preconditions (backups, replication lag) · Steps (restore DB to <time>, rebuild cluster from IaC/GitOps, re-point DNS/Gateway, rotate secrets,
re-enable jobs with idempotency guards, verify with synthetic tests) · Rollback/abort criteria · Communication plan · Post-recovery verification · Evidence to store
```

## Appendix F — Environment matrix

| Env | Account | Cluster | Data | Access | Retention |
|---|---|---|---|---|---|
| preview | dev | ephemeral namespace | synthetic | PR author + CI | TTL (e.g., 72 h) |
| staging | staging | dedicated | synthetic prod-shaped | engineers (SSO) | 30 days logs |
| prod | prod | dedicated, multi-AZ | production | JIT, read-only default | per policy |
| sandbox | sandbox | isolated pool | none | gateway only | minimal |

## Appendix G — The standard single-host deploy sketch (D16, Section 2.1)

Sketch for the base shape — names and header details **(verify against the
running versions)**; the portable contract of `PLAYBOOK_DEVOPS_FRONTEND-codex.md`
§4.1 binds the frontend assets.

`docker-compose.yml` (host):

```yaml
services:
  nginx:
    image: ghcr.io/<org>/<app>-nginx@sha256:<digest>   # pinned by digest (D8)
    ports: ["127.0.0.1:8080:8080"]                     # only the tunnel talks to it
    volumes:
      - ./nginx.conf:/etc/nginx/conf.d/default.conf:ro
    depends_on: [backend]
    restart: unless-stopped
  backend:
    image: ghcr.io/<org>/<app>-api@sha256:<digest>
    env_file: [secrets.env]                            # least-privilege values (§3.3)
    restart: unless-stopped
  frontend:                                            # static bundle, when not baked into nginx
    image: ghcr.io/<org>/<app>-web@sha256:<digest>
    restart: unless-stopped
  cloudflared:
    image: cloudflare/cloudflared:latest               # pin by digest in production
    command: tunnel --no-autoupdate run
    environment:
      - TUNNEL_TOKEN=${TUNNEL_TOKEN}                   # scope: this tunnel only
    restart: unless-stopped
```

`nginx.conf` (edge): `proxy_pass` to `backend:<port>` for `/api/`; the static
frontend served from the frontend image with the §4.1 cache and security
headers; `try_files $uri /index.html` for SPA fallback.

`cloudflared` config (dashboard or `config.yml`): one public hostname →
`http://nginx:8080`; WAF and cache rules stay at the Cloudflare edge.

GitHub Actions (deploy job, after build + push to GHCR with `permissions:
packages: write` and the hardened-workflow posture of §12):

```yaml
  deploy:
    needs: build
    runs-on: [self-hosted, single-host]    # or ubuntu-latest + SSH step
    steps:
      - run: docker compose pull && docker compose up -d
      - run: docker image prune -f
```

Rollback: redeploy the previous digest set (`docker compose up -d` from the
retained digests, or `git revert` of the manifest change and re-run the job).
Add-ons (managed Kubernetes, Terraform-managed landing zone) swap this file
for their own manifests; the pipeline shape above is the invariant.
