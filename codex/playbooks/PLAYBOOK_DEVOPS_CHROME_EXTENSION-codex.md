---
id: DEVOPS_CHROME_EXTENSION
version: 1.0.0
status: active
last_reviewed: 2026-11-19
review_cadence_days: 30
owner: extension + platform + security
depends_on: [MASTER, DEVOPS_INFRA, CHROME_EXTENSION, SECURITY, TESTS, AUDIT]
---

# PLAYBOOK_DEVOPS_CHROME_EXTENSION-codex.md — Shipping the browser extension: Chrome Web Store, Edge, Firefox and enterprise channels

<!-- Generated from PLAYBOOK_DEVOPS_CHROME_EXTENSION.md by generate-playbooks-codex.py. -->

> **Codex CLI** · [Catalog](../README-codex.md) · [Shared source](../../PLAYBOOK_DEVOPS_CHROME_EXTENSION.md)
>
> Use `codex-ollama` or `codex-openai`. Route `.github/workflows/**`, `extension/**` through `$recon` and record the applicable checks in `$spec-verify`.

How the Heimdall **Manifest V3 extension** (`PLAYBOOK_CHROME_EXTENSION-codex.md`) is built per
channel, verified, published to the **Chrome Web Store (CWS)**, **Microsoft Edge Add-ons**
and **Firefox AMO**, distributed to enterprises through **private listings or a
self-hosted CRX update feed with force-install policy**, rolled out in stages, observed,
contained and rolled back.

It specializes `PLAYBOOK_DEVOPS_INFRA-codex.md` (build once, sign/attest, progressive delivery,
evidence). The extension's design rules come from `PLAYBOOK_CHROME_EXTENSION-codex.md` §5
(manifest and permissions), §12 (enterprise policy and update control), §14 (store
compliance) and §18 (build and release); security from `PLAYBOOK_SECURITY-codex.md` §11 and
the extension threat model (`CHROME_EXTENSION` §13); evidence from `PLAYBOOK_TESTS-codex.md` §10
and `PLAYBOOK_AUDIT-codex.md` §8.

The rules that carry the whole file:

1. **Stores can't roll back.** Rollback means publishing a **higher version containing the
   revert**, plus a **kill switch** (managed policy and signed remote config) for immediate
   containment.
2. **Permissions are the release risk.** Permission or host-access increases are reviewed
   separately, batched, announced to admins ahead of time and never bundled with urgent
   fixes (users/admins may be prompted or the extension disabled until they accept).
3. **Channels are separate extensions.** Dev, staging, canary and stable have distinct
   extension IDs (`key`), names and API endpoints, never sharing credentials or data.
4. **The same reviewed bytes go everywhere.** The ZIP built and tested in CI is the exact
   package uploaded to each store; no rebuilds on the publisher's machine.
5. **Store accounts are crown jewels.** Group publishers, hardware-backed 2-step
   verification, minimum roles, API credentials only in protected CI environments.
6. **Listings, privacy answers and permission justifications are code**, diffed and
   reviewed with the permission register.
7. **No remote code, ever**; remote *data* only, validated and signed.
8. **Observe the fleet**: version distribution, errors, service-worker restarts, adapter match
   rates, enterprise policy states, store ratings.
9. **Humans submit and approve**; agents prepare artifacts and evidence.

> Verification note (as of 2026-11-19). Facts used here (Chrome Web Store API, staged rollout
> percentages, trusted testers/private/unlisted visibility, group publishers and mandatory
> 2-step verification, Edge Add-ons API, AMO signing and source-code submission rules, CRX
> update manifests and `ExtensionInstallForcelist`/`ExtensionSettings` policies) come from the
> stores' developer documentation and the extension playbook; **API versions, field names,
> rollout controls and review timelines change**: re-verify at adoption. Items marked
> **(verify)** depend on current store behavior. Thresholds are starting points.

---

## 1. Decisions up front (record each as an ADR)

| # | Decision | Recommendation | Rationale / alternatives |
|---|---|---|---|
| D1 | Primary store | **Chrome Web Store** (public or unlisted/private by audience) | Chrome/Edge/Brave/Opera reach; enterprise management |
| D2 | Additional stores | **Edge Add-ons** (same Chromium package, own listing/API), **Firefox AMO** only if a Firefox build is supported (separate build/tests), Safari by ADR | `CHROME_EXTENSION` §19 |
| D3 | Enterprise distribution | **Private CWS listing** (trusted testers/domain/group) as default; **self-hosted CRX + update manifest** where policy forbids store-hosted updates | Section 5 |
| D4 | Channels | `dev` (local), `staging` (internal), `canary` (trusted testers/pilot OU), `stable` (public/fleet); **separate IDs via `key`** | Section 2 |
| D5 | Versioning | **4-part version** `MAJOR.MINOR.PATCH.BUILD` (build from CI), `version_name` human-readable; build tied to the tag | Section 3 |
| D6 | Publishing automation | **CI publishes through store APIs** (CWS API, Edge API, AMO API) from a protected environment after human approval | Section 4 |
| D7 | Rollout | Trusted testers → **staged percentage** → 100% with health gates; deferred publish so you control go-live | Section 6 |
| D8 | Listing as code | `store/<store>/<locale>/` metadata, privacy practices, permission justifications, assets | Section 7 |
| D9 | Kill switch | Managed policy `KillSwitch` + signed remote config; tested every train | `CHROME_EXTENSION` §12.3 |
| D10 | Signing | Store-managed signing for CWS/Edge/AMO listed; **CRX3 signed with our key** only for self-hosted feeds (HSM-held) | Section 5 |
| D11 | Telemetry | Opt-in/policy-governed, versioned, redacted | Section 9 |

---

## 2. Channels, IDs and environments

| Channel | Audience | ID/key | API endpoint | Store/visibility |
|---|---|---|---|---|
| **dev** | Developers (unpacked) | Dev key | Local/preview API | None |
| **staging** | Internal QA | Staging key | Staging API | Private (trusted testers) or self-hosted CRX |
| **canary** | Pilot users/OU, internal dogfood | Canary key | Production API (pilot tenants/flags) | **CWS trusted testers/private group** |
| **stable** | Public/enterprise fleets | Stable key (the published item's ID) | Production API | CWS public/unlisted/private; Edge; AMO |

Rules: each channel is its **own store item** (own listing, own ID, own permissions register entry); never reuse an ID across channels; endpoints are baked per channel and validated against policy allowlists; telemetry carries `channel` and `version`.

---

## 3. Build, versioning and packaging

* **Build**: `pnpm`/Node pinned, frozen lockfile, `--ignore-scripts`, WXT (or Vite) per channel; manifest and **permission/host snapshot** generated and diffed; `minimum_chrome_version` set to the oldest supported (include Chrome Enterprise Extended Stable).
* **Version scheme**: `1.9.2.<build>`; each upload must have a **strictly higher** version than any previously uploaded (including rejected ones); `version_name` like `1.9.2 (canary)`; the tag `ext/v1.9.2` drives the base; `BUILD` increments in CI.
* **Package**: deterministic ZIP (sorted entries, fixed timestamps), **no source maps and no dev files**, only required assets/locales; verify **no `eval`/`new Function`/remote script URLs** via bundle scan; CSP check; size budget.
* **Attachments** (`DEVOPS` §5.2): SHA-256, SBOM (CycloneDX, including bundled libraries), provenance attestation, scan results; **source maps uploaded privately** to the error tracker with the release name.
* **Firefox build** (if supported): separate target from the same source, `web-ext lint`, AMO's **source-code submission** (the unminified source + reproducible build instructions) archived with the release.
* **Reproducibility**: rebuild verification on a schedule; the uploaded ZIP hash equals the CI artifact hash (checked by the publish job before upload).

---

## 4. Pipeline and publishing

### 4.1 Gates (all blocking)

| Gate | Source |
|---|---|
| Typecheck, lint, architecture rules (`chrome` only in `platform/`, layers) | `CHROME_EXTENSION` §3, §17 |
| Unit, ViewModel, contract (message protocol), integration (SW lifecycle, storage migrations from every released fixture) | `CHROME_EXTENSION` §17 |
| **E2E in real Chrome with the packaged ZIP** (popup, side panel, options, content scripts on fixture sites, policy tests with managed storage, upgrade N-1 → N, SW termination mid-flow, hostile-page tests) | `CHROME_EXTENSION` §17 |
| **Permission diff gate**: any new/changed `permissions`, `host_permissions`, `optional_*`, `content_scripts.matches`, `externally_connectable`, `web_accessible_resources` fails CI unless the permission register, justification text and security review are updated | `CHROME_EXTENSION` §5.2 |
| CSP/remote-code scan, dependency/SCA, secrets scan, SAST | `SECURITY` §11 |
| Accessibility (axe on UI surfaces), i18n completeness, size/performance budgets (SW cold start, content-script size) | `UI_UX`, `CHROME_EXTENSION` §16 |
| Store-policy lint: single-purpose statement present, privacy answers match behavior, no obfuscation, listing assets present | Section 7 |

### 4.2 Publish job (protected environment, human-approved)

```text
build/test (once) → artifact hash H → sign/attest/SBOM → approve (release owner; security if permissions changed)
→ upload ZIP to CWS (canary item) → submit for review with DEFERRED publish → wait for approval → install canary from store in a clean profile → e2e on the store-delivered build
→ upload same ZIP (stable item) / Edge / AMO → submit → after approval start staged rollout → gates → 100% → seal evidence
```

* **Chrome Web Store API** (v2 **(verify)**): authenticate with the publisher's service account or an OAuth client + refresh token stored as **environment secrets**; operations: upload package, publish (default vs **staged/deferred** publish), fetch item status, cancel submission. **Deferred publishing** keeps approved versions unpublished until you trigger go-live, aligning release timing with backend readiness.
* **Edge Add-ons API**: client ID + API key (environment secrets) for upload/publish/status; same package, separate listing/review.
* **Firefox AMO**: `web-ext sign --channel=listed|unlisted` with API key/secret (JWT); listed requires source submission when code is minified/bundled.
* **Idempotence and safety**: the job checks the current live version and refuses to upload a non-increasing version; records submission IDs; polls status with timeouts; on rejection it stops and files an incident with the reviewer message.
* Listing edits that the API doesn't cover are applied via the dashboard from Git-reviewed text using a checklist (no ad-hoc edits).

---

## 5. Enterprise distribution

| Channel | How | Notes |
|---|---|---|
| **Private CWS listing** (trusted testers, domain or group visibility) | Admin force-installs the item by ID via `ExtensionInstallForcelist`/`ExtensionSettings` with the CWS update URL | Store-managed updates; staged rollout and review apply |
| **Public CWS listing + admin policy** | Force-install/pin to toolbar; `runtime_blocked_hosts`, `blocked_permissions` | Admins control hosts/permissions at runtime |
| **Self-hosted CRX + update manifest** | `update_url` in the policy (`<id>;https://updates.example.com/ext/updates.xml`); CRX3 signed with **our private key** (HSM); HTTPS hosting; staged rollout by serving different manifests per OU/cohort | Required when store-hosted updates are disallowed; we own update safety |
| **Chrome Enterprise Core / Google Admin console** | Fleet management, OU-based rollout, reports | Staged policy rollout by OU mirrors canary → fleet |

**Self-hosted update manifest** (Appendix C): `gupdate` XML with `appid`, `codebase` (HTTPS URL to the CRX), `version`, `hash_sha256`; the CRX is signed, the feed is served from a hardened CDN with cache rules and monitored; **downgrade protection** (never serve lower versions), **key custody** (the signing key in KMS/HSM; rotation plan), and a **kill switch** unaffected by update availability. Distribute `ExtensionSettings` and `3rdparty` managed-storage JSON/ADMX examples in the admin guide (`CHROME_EXTENSION` §12, Appendix B).

---

## 6. Rollout, health gates and containment

### 6.1 Stages

| Stage | Population | Exit criteria |
|---|---|---|
| **Canary** | Trusted testers / pilot OU (≥ 1–2 days, ≥ N active users) | No P1/P2 defects; error and SW-restart rates within thresholds; adapter match rate stable |
| **Staged public/fleet** | 5% → 25% → 50% → 100% (store percentage rollout or OU-by-OU policy) | Gates at each step; bake times; reviews/support tickets monitored |
| **Full** | 100% | Post-release verification complete |

### 6.2 Health gates (automatic alert, human halt)

Extension error rate per version, **service-worker crash/restart counts**, message-protocol validation failures, SDK/API error rates by extension version, **adapter match failure rate** per target site, content-script exceptions, `upgrade-required` rates, policy-application failures (managed storage invalid), uninstall rate and store ratings/reviews keywords, enterprise support tickets. **Missing telemetry halts promotion.**

### 6.3 Containment toolbox

| Tool | Use |
|---|---|
| **Kill switch** (managed policy `KillSwitch`, signed remote config) | Disable page interaction/sync within minutes without a store release |
| **Feature flags / remote selector config (data only)** | Fix adapter breakage after a target site changes |
| **Backend gates** | Reject incompatible/insecure versions with `upgrade-required`; server-side mitigations |
| **Forward-fix release** | New higher version with the revert; request expedited review if available |
| **Halting a staged rollout** | Stop increasing the percentage; if a pause control is unavailable, publish a fix or use the kill switch **(verify store controls)** |
| **Self-hosted feed** | Serve the known-good version/pin; never serve lower than the installed unless a deliberate, tested downgrade procedure exists |

### 6.4 Permission changes (special procedure)

Announce to admins (changelog + admin guide) **at least one release ahead**; ship permission changes alone (no urgent fixes); canary with trusted testers first; provide `ExtensionSettings` guidance so admins can pre-approve; monitor disable/uninstall spikes after rollout; record approvals in the register.

---

## 7. Listing, privacy and compliance as code

```text
store/
├── chrome/{en,es,pt-BR,…}/ name.txt  short_description.txt  description.md  single_purpose.md  permission_justifications.md  privacy_practices.yaml  screenshots/  promo/
├── edge/…   firefox/…
├── privacy/ data_inventory.md  privacy_policy_url  limited_use_statement.md
└── changelog/ user_facing.md  admin_facing.md       (permission changes, policy keys, deprecations)
```

* **Single purpose** statement, **permission justifications** (one per permission/host pattern, reusing `docs/permissions-register.md`), and **privacy practices** answers (data types collected, purposes, certifications such as limited use) are reviewed by privacy/security CODEOWNERS and **checked against actual behavior** (manifest, telemetry config, network allowlist) in CI.
* **Policy checklist** per release: no remote code, no obfuscation, accurate description, working support/privacy URLs, accessible UI, no misleading install flows, data-use disclosure matches the build; in-product permission/data explanations (`CHROME_EXTENSION` §14).
* **Localization** pipeline for listing text and in-product strings; screenshots per locale/theme generated by Playwright.
* **Store review timelines** (hours to days; longer with broad hosts or sensitive permissions) are planned into the train; high-risk changes go first to canary.

---

## 8. Security and secrets

| Item | Handling |
|---|---|
| **Publisher accounts** | Group publisher; organization-owned; **hardware-backed 2-step verification**; owners ≤ 3; separate release-manager role; recovery contacts verified; no personal accounts |
| **CWS API credentials** | Service account/OAuth refresh token in the protected `extension-publish` environment; scoped to the publisher; rotated; usable only by the publish job |
| **Edge/AMO credentials** | Environment secrets, rotated, least privilege |
| **CRX signing key** (self-hosted) | HSM/KMS, never on runners/laptops; signing job isolated and approval-gated; rotation and revocation plan; public key pinned in the extension manifest `key` per channel |
| **Manifest `key` (public)** | Committed per channel to keep IDs stable (dev/staging/canary); the published CWS item's ID is store-controlled |
| **Supply chain** | Frozen lockfile, `--ignore-scripts`, cooldown for fresh package versions, SCA, SBOM, bundle review for libraries that execute dynamic code; third-party library allowlist |
| **Listing tampering** | Listing changes only from reviewed Git state; publisher audit log monitored; alerts on unexpected submissions/ownership changes |
| **Remote config/selectors** | Signed, schema-validated data; no executable content (`CHROME_EXTENSION` §9.2) |

Compromise runbooks: store account takeover, API credential leak, CRX key leak, malicious dependency (Appendix E).

---

## 9. Observability

* **Opt-in/policy-governed telemetry** with `channel`, `version`, Chrome version, OS, policy hash: SW restarts, RPC error codes, storage migration outcomes, adapter match rates, permission grants, update success.
* **Store dashboards**: weekly users, installs/uninstalls, ratings/reviews, crash stats if available; **Chrome Browser Cloud Management** reports for enterprise fleets (versions, policy state).
* **Version distribution** dashboard with release markers; alerts on old-version tails after a security fix.
* Admin diagnostics bundle (`CHROME_EXTENSION` §12.5) referenced in support runbooks.

---

## 10. Evidence and compliance

Per release (`DEVOPS` §8): ZIP hash and store submission IDs, SBOM, provenance, test/e2e/policy/upgrade reports, **permission diff and register update**, listing/privacy diff, approvals (including security for permission changes), canary results, rollout log, kill-switch drill result. CRA applicability for distributed extensions: assess with counsel (reporting obligations from 2026-09-11, most others from 2027-12-11).

---

## 11. Release graph

```yaml
graph: extension-release
version: 1
state: { version, zip_sha256, permission_diff, listing_diff, store_submissions, canary_result, rollout_percent }
nodes:
  build_test:    { type: deterministic, runs: [unit, contract, e2e_packaged, policy, upgrade, hostile_page, a11y, perf, bundle_scan] }
  permission_gate: { type: deterministic, rule: fail_if_permissions_changed_without_register_and_security_review }
  approve:       { actor: human, authority: release_owner, plus: security_if_permissions_changed }
  upload_canary: { type: deterministic, store: cws_private_trusted_testers, publish: deferred }
  canary_verify: { type: deterministic, steps: [install_from_store_clean_profile, e2e, telemetry_health_24h] }
  upload_stable: { type: deterministic, stores: [cws, edge, amo_if_supported], publish: deferred }
  staged:        { type: analysis, steps: [5, 25, 50, 100], gates: [errors, sw_restarts, adapter_match, api_errors, uninstall_rate] }
  contain:       { type: deterministic, actions: [kill_switch, remote_config_fix, forward_fix_release] }
terminals: { released: stable_100_verified, contained: gate_failure_handled, escalated: human_decision }
forbidden: [publish_without_approval, rebuild_after_test, permission_change_bundled_with_hotfix, remote_code]
```

---

## 12. Working with Codex CLI and automation

* Agents prepare the manifest/permission diff, justification text drafts, listing localization, release notes and checklists via PRs; **submission/publishing credentials stay in the protected job**; agents never approve submissions or hold store roles.
* Skills: `ext-release-readiness` (compile evidence, verify hash equality, run the permission gate), `permission-change-review` (register + justification + admin communication), `store-listing-diff`, `ext-rollout-health-report` (read-only), `selector-hotfix` (remote config data change with schema validation).
* Use the feature-delivery graph with the **security fan-out** (`MASTER` §6.1–§6.2) for permission, CSP, messaging-contract or update-feed changes.

---

## 13. Anti-patterns (reject in review)

| Anti-pattern | Why it fails |
|---|---|
| Uploading from a developer's machine; rebuilding after tests | Untested/unreviewed bytes |
| Sharing one extension ID/listing across channels | Cross-environment contamination |
| Bundling permission increases with bug fixes | Users/admins blocked or extension disabled during incidents |
| Personal publisher accounts; single owner; no hardware 2SV | Account takeover/loss |
| API credentials on laptops or in repos | Credential theft |
| Remote code, obfuscation or undeclared data use | Policy rejection/takedown |
| Self-hosted CRX key on CI runners | Update hijack |
| No kill switch or remote-config fix path | Hours/days to contain issues |
| Skipping canary/trusted testers | Public regressions |
| Listing/privacy answers edited ad hoc | Misdeclaration and rejection |
| Ignoring version-distribution tail after security fixes | Vulnerable old versions persist |
| Rolling back by "unpublishing" | Breaks users; not a recovery plan |

---

## 14. Definition of done and checklists

### 14.1 New channel/store DoD

- [ ] Separate item/ID/key, listing, endpoints, telemetry tags; registered in the permissions register.
- [ ] Publish job in a protected environment with scoped secrets; version monotonicity check; hash equality check.
- [ ] Deferred/staged publishing configured; canary group defined; rollback = forward-fix + kill switch rehearsed.
- [ ] Listing, privacy practices and permission justifications in Git with CODEOWNERS; CI consistency checks.
- [ ] Dashboards and alerts for version distribution, errors, SW restarts, adapter match; runbooks linked.

### 14.2 Per-release checklist

- [ ] Version strictly increases; build artifact hash recorded; SBOM/provenance attached; no source maps in ZIP.
- [ ] Permission diff clean or approved (register, security, admin communication).
- [ ] Packaged-app e2e, policy, upgrade, hostile-page, a11y, perf suites green.
- [ ] Canary verified from the store in a clean profile; staged rollout gates configured.
- [ ] Kill switch drill passed this train; evidence sealed.

### 14.3 Quarterly checklist

- [ ] Rotate API credentials/keys; review publisher roles and 2SV; test account-recovery.
- [ ] Re-verify store policies/APIs; refresh lint rules; audit the permission register.
- [ ] Rehearse key-compromise and takedown runbooks; review old-version tail.
- [ ] Review enterprise admin guide, policy samples and update-feed health.

---

## Appendix A — Publish workflow skeleton (GitHub Actions; verify store API specifics)

```yaml
name: extension-release
on: { push: { tags: ["ext/v*"] } }
permissions: {}
jobs:
  build-test:
    runs-on: ubuntu-24.04
    permissions: { contents: read, id-token: write, attestations: write }
    steps: [checkout, setup-node-pnpm, install-frozen, typecheck-lint-arch, unit-contract-integration, build-zip(channel matrix), bundle-scan, permission-diff-gate, e2e-packaged(chrome stable+min), sbom, attest, upload-artifact]
  publish-canary:
    needs: build-test
    environment: extension-publish            # required reviewers; secrets: CWS credentials (scoped), EDGE_*, AMO_*
    permissions: { contents: read }
    steps:
      - download-artifact
      - run: ./scripts/verify-hash.sh && ./scripts/assert-version-increases.sh
      - run: ./scripts/cws-upload.sh --item "$CWS_CANARY_ITEM" --zip dist/ext-canary.zip --publish-type deferred
      - run: ./scripts/cws-wait-review.sh --item "$CWS_CANARY_ITEM" --timeout 48h
  verify-canary:
    needs: publish-canary
    steps: [install-from-store-clean-profile, e2e-smoke, wait-telemetry-window, gate]
  publish-stable:
    needs: verify-canary
    environment: extension-publish-prod       # second approval
    steps: [cws-upload-stable-deferred, edge-upload, amo-sign-if-supported, wait-review, start-staged-rollout 5%, watch-gates, promote-or-contain, seal-evidence]
```

## Appendix B — Permission diff gate (outline)

```text
inputs: previous released manifest snapshot, new generated manifest
compare: permissions, optional_permissions, host_permissions, optional_host_permissions, content_scripts[*].matches/world, externally_connectable, web_accessible_resources, content_security_policy, incognito, minimum_chrome_version
rule: any addition/broadening → require (1) permissions-register diff with justification, (2) security approval label, (3) admin changelog entry, (4) separate release (no bug-fix bundling)
output: markdown report attached to the PR and to the evidence bundle
```

## Appendix C — Self-hosted update manifest (`updates.xml`)

```xml
<?xml version="1.0" encoding="UTF-8"?>
<gupdate xmlns="http://www.google.com/update2/response" protocol="2.0">
  <app appid="abcdefghijklmnopabcdefghijklmnop">
    <updatecheck codebase="https://updates.heimdall.example/ext/heimdall-1.9.2.5.crx" version="1.9.2.5" hash_sha256="<sha256-of-crx>" />
  </app>
</gupdate>
```

Policy fragment: `ExtensionSettings: { "<id>": { "installation_mode": "force_installed", "update_url": "https://updates.heimdall.example/ext/updates.xml", "toolbar_pin": "force_pinned" } }`. Serve over HTTPS only; never serve a lower version than the latest approved; sign CRX3 with the HSM-held key.

## Appendix D — Version scheme

| Field | Example | Rule |
|---|---|---|
| `version` | `1.9.2.17` | MAJOR.MINOR.PATCH.BUILD, each ≤ 65535; strictly increasing per item |
| `version_name` | `1.9.2 (canary)` | Human readable |
| Tag | `ext/v1.9.2` | Source of MAJOR.MINOR.PATCH; BUILD from CI run counter |
| Channel IDs | dev/staging/canary/stable | Separate `key` per channel; separate store items |

## Appendix E — Runbooks

```text
Store rejection: read reviewer message → fix cause or answer with evidence → don't resubmit blindly → add a lint/test to catch it.
Takedown/suspension: contact store support with evidence → keep the kill switch ready → communicate to admins → remediate and resubmit.
Publisher account compromise: revoke API credentials, rotate roles/2SV, audit recent submissions/listing changes, verify live version hashes, publish a clean higher version, enable monitoring, incident report.
CRX key leak: revoke/rotate key and manifest key pins where applicable, re-issue signed updates from the new key via a coordinated policy change, notify admins.
Malicious dependency: kill switch if needed, rebuild without it, publish forward-fix, audit SBOM, advisory.
Adapter breakage after a site change: push a validated remote selector update (data), then ship a code fix in the next train.
Chrome regression: pin min versions in policy guidance, hotfix workaround, track upstream bug.
```

## Appendix F — Support matrix template

```markdown
| Channel | Store/feed | Audience | Visibility | Rollout | Rollback | Owner |
| canary | CWS private (trusted testers) | pilot/OU | private | 100% of testers | forward-fix + kill switch | extension |
| stable | CWS public/unlisted | all | public | 5→25→50→100 | forward-fix + kill switch | extension |
| edge | Edge Add-ons | all | public | per store | forward-fix | extension |
| enterprise-self | self-hosted CRX feed | regulated fleets | policy | by OU/manifest | serve known-good/pin | platform |
```
