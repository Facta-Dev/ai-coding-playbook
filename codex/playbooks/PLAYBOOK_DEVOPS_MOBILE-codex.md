---
id: DEVOPS_MOBILE
version: 1.0.0
status: active
last_reviewed: 2026-11-19
review_cadence_days: 30
owner: mobile + platform + security
depends_on: [MASTER, DEVOPS_INFRA, FRONTEND_MOBILE, MOBILE_ANDROID_KOTLIN, MOBILE_IOS_SWIFT, SECURITY, TESTS, AUDIT]
---

# PLAYBOOK_DEVOPS_MOBILE-codex.md — Mobile delivery: signing, store releases, staged rollout, OTA (React Native · Android · iOS)

<!-- Generated from PLAYBOOK_DEVOPS_MOBILE.md by generate-playbooks-codex.py. -->

> **Codex CLI** · [Catalog](../README-codex.md) · [Shared source](../../PLAYBOOK_DEVOPS_MOBILE.md)
>
> Use `codex-ollama` or `codex-openai`. Route `.github/workflows/**`, `fastlane/**`, `android/**`, `ios/**` through `$recon` and record the applicable checks in `$spec-verify`.

How every Heimdall **mobile app** (the three variants **Game, Market, Avatar**, built in
React Native/Expo or natively in Kotlin and Swift) is built, signed, tested on real
devices, submitted to **Google Play** and the **App Store**, rolled out in stages, observed,
halted and fixed. It covers CI runners, credentials and signing custody, store metadata as
code, release trains, OTA updates, enterprise distribution and runbooks.

It specializes `PLAYBOOK_DEVOPS_INFRA-codex.md` (build once, sign, promote, progressive delivery,
evidence) and implements the release sections of `PLAYBOOK_FRONTEND_MOBILE-codex.md` §18,
`PLAYBOOK_MOBILE_ANDROID_KOTLIN-codex.md` §18 and `PLAYBOOK_MOBILE_IOS_SWIFT-codex.md` §18. Store
requirements and budgets come from those playbooks (target API, 16 KB page size, Play
Billing, Xcode floor, privacy manifests, device tiers), security from `PLAYBOOK_SECURITY-codex.md`
(§11 supply chain, §13 secrets), evidence from `PLAYBOOK_TESTS-codex.md` §10 and
`PLAYBOOK_AUDIT-codex.md` §8.

The rules that carry the whole file:

1. **Stores cannot be rolled back, so prevention and containment are the strategy**:
   rigorous pre-submit gates, staged rollout with halt criteria, remote kill switches, OTA
   for JS-only fixes, and a fast forward-fix path.
2. **One variant = one app record = one pipeline.** Game, Market and Avatar have separate
   bundle IDs, credentials, entitlements, listings and dashboards, produced by one reusable
   workflow.
3. **Signing keys never touch developer machines or build runners' disks.** Upload keys and
   store API keys live in a secret manager/HSM and are used by an isolated, approval-gated
   release job.
4. **Version numbers are generated, monotonic and traceable** to a commit and a tag.
5. **Test on real devices, including the Low pool**, before any store submission;
   performance and crash gates are release criteria, not afterthoughts.
6. **Store metadata, privacy declarations and entitlements are code**, reviewed by
   privacy/legal owners and diffed in every release.
7. **OTA is for JS/assets only**, within store policy, behind channels, runtime versions and
   staged rollout; it never changes native code, permissions or entitlements.
8. **Humans own submissions and escalations** (new permissions, background location,
   payments, age ratings); agents prepare and verify.
9. **Every release produces an evidence bundle** (builds, symbols, SBOM, test/perf results,
   store-form diffs, approvals).

> Verification note (as of 2026-11-19). Store and toolchain facts used here come from the
> mobile playbooks and current vendor documentation: Google Play requires apps and updates
> to **target Android 16 (API 36)** since 2026-08-31 **(verify next-year deadline)**;
> **16 KB page-size** support for native code has dated enforcement that has been extended
> before **(verify current date)**; the App Store floor is **Xcode 26 / iOS 26 SDK** since
> 2026-04-28 **(verify iOS 27 SDK deadline)**; Xcode 27.2 requires Apple silicon and macOS
> 26.6+; React Native 0.88 / Expo SDK 58 are current. Credential and API details (App Store
> Connect API roles, Play Developer API permissions, EAS options, fastlane versions) change:
> re-verify at adoption. Thresholds are starting points to calibrate on your telemetry.

---

## 1. Decisions up front (record each as an ADR)

| # | Decision | Recommendation | Rationale / alternatives |
|---|---|---|---|
| D1 | CI platform | **GitHub Actions** (reusable workflow per platform) with **Apple-silicon macOS runners** for iOS and Linux runners for Android; **EAS Build** acceptable for RN/Expo by ADR | Same governance as other deliverables |
| D2 | Build orchestration | **fastlane** (or direct `gradle`/`xcodebuild` + store APIs) wrapped by pipeline scripts; **EAS Build/Submit/Update** for Expo projects | Declarative, scriptable, reviewable |
| D3 | Android signing | **Play App Signing**; **upload key** held in KMS/HSM or a locked secret store, used only by the release job | Key loss is recoverable via Google; app signing key never leaves Google |
| D4 | iOS signing | **App Store Connect API key** + **cloud-managed signing** in CI (or fastlane `match` with an encrypted private repo by ADR); no certificates on developer laptops for releases | Reduces certificate sprawl |
| D5 | Distribution tracks | Android: internal → closed → open → production; iOS: TestFlight internal → external → App Store phased release | Section 7 |
| D6 | OTA | **EAS Update** (RN/Expo) with channels + runtime versions; native apps use remote config/feature flags instead | Section 7.5 |
| D7 | Store metadata | **Metadata as code** (fastlane `deliver`/`supply` or direct API) in the repo, per variant and locale | Section 8 |
| D8 | Versioning | Marketing version from the tag (`mobile-<variant>/vX.Y.Z`), **build number from the pipeline** (monotonic) | Store requirement |
| D9 | Device testing | **Real-device pool (Low/Mid/High)** + cloud farm (Firebase Test Lab/BrowserStack/AWS Device Farm) | `FRONTEND_MOBILE` §3, §17 |
| D10 | Health gates | Crash-free sessions/users, ANR, startup, jank, IAP/auth/push success from Crashlytics/Sentry/Play vitals/App Store metrics | Section 9 |
| D11 | Enterprise distribution | Managed Google Play private apps, Apple Business Manager custom apps/unlisted, MDM-managed config | Section 10 |
| D12 | Release cadence | **Release trains** (e.g., every 2 weeks) with trunk-based development and feature flags; hotfix path outside the train | Section 7 |

---

## 2. Deliverables, accounts and credentials

### 2.1 Deliverables per variant

| Variant | Android | iOS | RN/Expo extras |
|---|---|---|---|
| **Game** | AAB + Play Asset Delivery packs, mapping/native symbols | IPA + Background Assets packs, dSYMs | EAS Update channel (if RN) |
| **Market** | AAB (small), mapping | IPA, dSYMs | EAS Update channel (if RN) |
| **Avatar** | AAB + PAD packs, mapping/native symbols | IPA + Background Assets packs, dSYMs | EAS Update channel (if RN) |

Each variant has its own **bundle ID/package**, app record, store listing, entitlements, push credentials and associated-domain files (hosted via `DEVOPS_FRONTEND`).

### 2.2 Accounts and roles

* **Apple Developer Program (organization)** and **Google Play Console (organization, verified)** owned by the company, never by an individual; enrollment documents (D-U-N-S, legal entity) recorded; **2FA/passkeys mandatory**, hardware keys for admins.
* **Least-privilege roles**: Apple Account Holder/Admin limited to 2–3 people; App Manager/Developer roles for release automation; Play Console permissions split (release manager, store listing, financial); **separation of duties** between those who build and those who release.
* Account-recovery procedures, contacts and legal ownership documented; **account compromise runbook** (section 12).

### 2.3 Credential inventory (stored as environment secrets or KMS; rotated; owned)

| Credential | Use | Notes |
|---|---|---|
| App Store Connect API key (`.p8`, key ID, issuer ID) | Upload builds, TestFlight, metadata, phased release | Team key with the **minimum role** (App Manager/Developer); rotate; used only by release job |
| Distribution certificate/profiles | iOS signing | Cloud-managed signing via API where possible; expiry alerts (30/14/7 days) |
| APNs auth key (`.p8`) | Push (backend) | Held by the notifications service secret store, not by the mobile pipeline |
| Play Developer API service account | Upload AAB, manage tracks/rollouts/listing | Role limited to release management; key rotated; no console owner role |
| **Android upload keystore/key** | Sign uploads | KMS/HSM or encrypted secret store; password separate; documented reset procedure |
| FCM service account | Push (backend) | Backend only |
| EAS access token | EAS Build/Submit/Update | Robot user, scoped, rotated |
| Crash/symbol service tokens | Upload dSYMs/mappings/sourcemaps | Scoped to upload |
| Third-party SDK keys (maps, analytics) | Build-time injection | Restricted by package/bundle ID and signing cert hashes |

**No credentials in repositories, build logs or artifacts**; build logs scrub secrets; PR workflows never receive them.

---

## 3. Signing and provisioning

### 3.1 Android

* **Play App Signing** enabled; the pipeline signs the AAB with the **upload key** (from the secret store, in memory only) and uploads through the Play Developer API.
* Keep the **upload key certificate fingerprint** documented; if the key is lost or compromised, use Play's upload-key reset process; the app signing key stays with Google.
* Per-variant Maps/OAuth/Firebase keys are restricted to the **app signing certificate SHA-256** (Play-managed) and the upload cert for internal builds.

### 3.2 iOS

* Prefer **App Store Connect API–driven signing** (cloud-managed certificates/profiles) in CI; if `match` is used, the encrypted repo is accessible only to the release job.
* **Entitlement and Info diffs** (capabilities, background modes, associated domains, usage strings) are generated from the build and reviewed by CODEOWNERS (security/privacy) on every release.
* **Expiry monitoring** for certificates, profiles, push keys and associated-domain files with alerts.
* **TestFlight** builds use the same signing path as production (no separate "beta" signing hacks).

### 3.3 React Native / Expo

* EAS credentials service or self-managed credentials by ADR; **continuous native generation** keeps native projects reproducible; config plugins checked into Git (`FRONTEND_MOBILE` §5).
* OTA bundles are signed (code signing for updates where supported) and constrained by runtime version.

---

## 4. Build pipeline

### 4.1 Runners and toolchains

| Concern | Standard |
|---|---|
| **iOS** | Ephemeral Apple-silicon macOS runners; **pinned Xcode** (27.x for new SDK, 26.x while the floor applies) and macOS version; SwiftPM `Package.resolved` committed; project generated from the manifest (`MOBILE_IOS_SWIFT` §5); no GUI-only settings |
| **Android** | Linux runners; pinned JDK/Gradle/AGP (AGP 9 notes in `MOBILE_ANDROID_KOTLIN` §1.1); Gradle dependency verification, configuration/build cache (cache keys include lockfiles; release builds don't restore PR-written caches) |
| **RN/Expo** | Pinned Node/pnpm, `expo-doctor`, frozen lockfile, `--ignore-scripts` by default, prebuild in CI; EAS Build or self-hosted runners |
| **Isolation** | Release/signing jobs run on **separate, restricted runners**; build jobs have no store credentials |

### 4.2 Variant matrix

One reusable workflow, parameterized by `variant ∈ {game, market, avatar}` and `platform ∈ {android, ios}`; shared steps: checkout → toolchain → dependency install (frozen) → lint/tests → **version stamping** → build → sign (release job only) → symbols → SBOM → artifacts.

### 4.3 Versioning

* Marketing version = tag (`mobile-market/v2.4.0`); **build number = pipeline counter** (e.g., run number scaled per variant) for Android `versionCode` and iOS `CFBundleVersion`; monotonic and never reused; both embedded in diagnostics.
* RN/Expo: `runtimeVersion` policy tied to native fingerprint/app version so OTA updates only reach compatible binaries.

### 4.4 Outputs retained per build

AAB/IPA, **dSYMs**, Android **mapping.txt** and native symbols, source maps (RN), **SBOM** (CycloneDX from Gradle/SwiftPM/npm), size report (per ABI/device), **permission/entitlement diff**, 16 KB alignment report, privacy-manifest report, build provenance attestation; symbols/mappings are uploaded to the crash service before the store submission.

### 4.5 Pre-submit policy lint (blocking)

| Check | Android | iOS |
|---|---|---|
| Toolchain/target | `targetSdk` meets Play's current floor; `compileSdk` per playbook | Built with a store-accepted Xcode/SDK |
| Native libraries | **16 KB page-size** alignment verified for every `.so` | n/a |
| Billing | Play Billing Library at the required major | StoreKit entitlements/products configured |
| Permissions/entitlements | Merged manifest diff vs register; no unexpected sensitive permissions; foreground-service types declared | Info.plist usage strings specific; background modes limited; entitlements diff |
| Privacy | Data safety form matches SDK/data behavior | `PrivacyInfo.xcprivacy` for app + SDKs; nutrition labels match; required-reason APIs declared |
| Account/UGC/AI | Account deletion path; reporting/blocking; AI disclosure | same |
| Login | Credential Manager/passkeys config | **Sign in with Apple** present when other social logins exist |
| Review readiness | Demo account, test instructions, location simulation steps (Game) | same |
| Size/budgets | Download size per device within budget | App thinning size within budget |

---

## 5. Quality gates before any store

* **Automated**: unit/ViewModel, contract, UI tests, architecture, SAST/SCA/secrets, dependency/SBOM, accessibility checks (`UI_UX` §17).
* **Device lab**: nightly and release-candidate runs on the **real Low/Mid/High pool** + cloud farm: cold/warm start, scroll jank, memory, battery (Game), thermal, scene frame time (3D), push delivery, deep links, offline/slow-network, location simulation, audio route changes; results compared against budgets (`FRONTEND_MOBILE` §3, §17.4).
* **Store pre-checks**: Play **pre-launch report** (crashes, accessibility, security warnings), TestFlight processing, App Store validation (`xcrun`/Transporter validation) before submission.
* **Security**: MobSF-class scans, secrets scan of artifacts, binary hardening checks, network security config/ATS review, Play Integrity/App Attest configuration verification.
* **Upgrade tests**: install N−1 → update to N preserving data/tokens/migrations.
* Failures block the release candidate; waivers have owner and expiry.

---

## 6. Branching and release trains

```text
trunk (main, flags on) ── release candidate tag mobile-<variant>/vX.Y.Z-rc.N ── internal testing ── beta ── staged production
hotfix: PR to main → patch tag → expedited gates → targeted staged rollout (or OTA if JS-only and policy-compliant)
```

* **Train cadence** (e.g., every 2 weeks): code freeze for risky changes, feature flags default off for incomplete work, release manager rotation, go/no-go checklist.
* **Store lead times** are part of planning (review durations vary; budget buffers); submit early for features needing new permissions/entitlements/declarations.
* **Release notes** generated from the changelog, reviewed for accuracy and localization.

---

## 7. Rollout, halting and containment

### 7.1 Android (Google Play)

| Stage | Mechanism |
|---|---|
| Internal testing | Immediate availability to internal testers; every RC |
| Closed/open testing | Beta cohorts; feedback and vitals reviewed |
| **Production staged rollout** | 1% → 5% → 20% → 50% → 100% via the Play Developer API (`userFraction`), with bake times and gates; **halt** at any stage; "managed publishing" to control go-live timing |
| Asset delivery | **Play Asset Delivery** packs (install-time/fast-follow/on-demand) versioned with the AAB |
| Forced upgrades | In-app updates API (immediate/flexible) driven by remote `minSupportedVersion` |

### 7.2 iOS (App Store)

| Stage | Mechanism |
|---|---|
| TestFlight internal | Every RC (automatic processing) |
| TestFlight external | Beta app review; groups per variant/market |
| **Phased release** | 7-day automatic phased release; **pause** if gates fail; manual release control option |
| Expedited review | Reserved for critical fixes with a documented request process |
| Background Assets | Asset packs versioned and hosted per variant |

### 7.3 Halting criteria (automatic alert, human halt)

Crash-free users/sessions below threshold (e.g., < 99.5% on the Low pool or any statistically significant drop vs previous version), ANR rate above Play's bad-behavior threshold **(verify thresholds)**, startup/jank regressions, spike in auth/IAP/push failures, store review feedback anomalies, security issue. **Missing metrics halt promotion.** Halting never depends on one person: on-call can pause.

### 7.4 Containment toolbox (stores can't roll back)

| Tool | Use |
|---|---|
| **Remote config / kill switches** | Disable features (AR, background location, voice, 3D engines, checkout provider) in seconds |
| **Backend compatibility gate** | `upgrade-required` for broken versions; server-side mitigation (rate limits, validation) |
| **OTA fix** (RN/Expo) | JS/asset-only patches through staged channels |
| **Forward-fix release** | Patch version through hotfix path; expedited review where justified |
| **Store actions** | Halt staged rollout (Play); pause phased release (iOS); remove from sale only as a last resort |

### 7.5 OTA updates (EAS Update) policy

* Allowed: JS bundle and asset changes compatible with the installed **runtime version**; bug fixes, copy, config, non-native logic.
* **Forbidden via OTA**: native dependencies, new permissions/entitlements, changes that alter store-reviewed functionality or bypass review.
* **Channels**: `staging` (internal), `production`; **staged rollout percentages**, health-gated; **rollback** by republishing the previous update/rollout control; every update is tied to a commit/tag, signed, with evidence.
* Version skew: OTA bundles carry a minimum native fingerprint; incompatible binaries ignore the update.

---

## 8. Store metadata, privacy and compliance as code

* **Repository layout**: `store/<variant>/{android,ios}/metadata/<locale>/` (title, subtitle, descriptions, keywords, release notes), screenshots/previews (generated by Playwright/Maestro/fastlane snapshot where feasible), `privacy/` (App Privacy answers, Data Safety form mapping), `age-rating/`, `review-notes.md` (demo credentials in the secret store, not in Git), `permissions-justifications.md`.
* **Upload** through fastlane (`deliver`/`supply`) or the App Store Connect/Play Developer APIs; **dry-run diff** in PRs; CODEOWNERS include privacy/legal for privacy/age/payment files.
* **Privacy accuracy check**: CI compares declared data collection with the SDK/dependency register and permission manifests; any new SDK or permission requires an updated declaration before the build can ship.
* **Policy checklists** (`FRONTEND_MOBILE` §15.3): Sign in with Apple, account deletion, payments rules (digital goods via store billing), UGC/AI moderation, age rating, loot-box odds disclosure and regional restrictions, background location justification (Game), foreground-service declarations.
* **Localization**: strings and metadata localized through a controlled workflow; screenshots per locale/device class.

---

## 9. Observability and health gates

| Signal | Source |
|---|---|
| Crash-free users/sessions, ANR, startup, jank, memory | Crashlytics/Sentry, **Play vitals**, App Store Connect metrics, **MetricKit**, Macrobenchmark/XCTest in CI |
| Device-class dimension | Low/Mid/High tier tagged on every event (`FRONTEND_MOBILE` §3.3) |
| Funnels | Onboarding → registration → verification → first value; checkout; encounter; avatar session |
| Push | Delivery/open rates, token churn, permission opt-in |
| IAP/payments | Success/error rates by store and country |
| Network/API | Error rates by app version, `upgrade-required` counts |
| Store reviews | Rating trend and keyword alerts per version |
| Release markers | Version/build/rollout stage on dashboards |

Dashboards are per variant and per platform; alerts route to the mobile on-call; every alert links to the halting runbook.

---

## 10. Enterprise and alternative distribution

| Channel | Use | Notes |
|---|---|---|
| **Managed Google Play (private apps)** | Android Enterprise fleets | Publish privately to organizations; managed configuration; staged rollout still applies |
| **Apple Business Manager custom apps / unlisted distribution** | B2B apps | Per-organization availability; MDM deployment |
| **TestFlight / Firebase App Distribution** | Internal and partner testers | Time-limited; access lists audited |
| **MDM (Intune/Jamf/Workspace ONE)** | Fleet policies, managed app config, forced updates | Config schema documented; privacy-aware |
| **Alternative stores** (Huawei AppGallery, EU alternative marketplaces) | By ADR only | Separate builds/signing/compliance, no shared credentials |
| **Direct APK/sideload** | Internal QA only | Never for customers; signed with distinct internal key |

---

## 11. Security and compliance

* **Supply chain**: Gradle dependency verification; SwiftPM resolved pins; npm lockfile + cooldown for fresh versions; SBOM per build; third-party SDK inventory feeds privacy declarations (`SECURITY` §11, `AUDIT` §12).
* **Secrets**: store/signing credentials only in the release job; build logs scrubbed; artifacts scanned for secrets; push provider credentials live in the backend.
* **Evidence bundle** (`DEVOPS` §8): artifacts + hashes, symbols, SBOM, provenance, test/perf/device-lab reports, store-form and entitlement diffs, approvals, rollout log, crash/vitals snapshots at each stage.
* **CRA**: distributed apps are products with digital elements for EU purposes (confirm with counsel): vulnerability handling, SBOM and security-update delivery are pipeline outputs; reporting obligations apply from 2026-09-11 and most others from 2027-12-11.
* **Change control**: new permissions, entitlements, background modes, payment flows and age-rating changes need security/privacy approval before submission.

---

## 12. Runbooks (required)

| Runbook | Key steps |
|---|---|
| **Store rejection** | Read rejection details; fix or respond with evidence; do not resubmit blindly; update checklists/tests to catch the cause |
| **Crash/ANR spike** | Halt rollout; identify device class/version; kill switch or OTA fix; hotfix train; postmortem |
| **Expired/revoked certificate or key** | Rotate via API; update secrets; verify builds; invalidate leaked credentials |
| **Compromised store account or API key** | Revoke keys, rotate credentials, audit recent releases/listing changes, contact store support, lock down roles, verify binaries and metadata |
| **Bad OTA update** | Roll back the OTA channel/rollout, publish fixed update, review gates |
| **Payment/IAP incident** | Disable provider via remote config, reconcile entitlements, communicate |
| **Policy/deadline change** | Track store announcements; open work item with owner/date; update lint checks |
| **Upload key loss (Android)** | Play upload-key reset process; update CI secrets |
| **Push credential expiry/outage** | Rotate APNs/FCM credentials in the backend; verify delivery; reconcile |

---

## 13. Working with Codex CLI and automation

* Agents author workflows, fastlane/EAS config, metadata files, release notes and policy-lint scripts via PRs; **they never hold store credentials or approve submissions**; submission jobs run only in protected environments after human approval.
* Skills: `release-readiness-mobile` (run the pre-submit lint, assemble evidence), `store-metadata-review` (diff listing/privacy declarations against SDK/permission registers), `entitlement-diff-review`, `ota-update-review` (verify JS-only compatibility), `rollout-health-report` (read-only vitals summary).
* Use the feature-delivery graph with the security fan-out (`MASTER` §6.1–§6.2) for changes to signing, permissions, entitlements, background modes, payments or privacy declarations; the mobile release graph below governs submissions.

```yaml
graph: mobile-release
version: 1
state: { variant, platform, version, build_number, artifact_hash, symbols_uploaded, store_lint, device_lab, store_forms_diff, rollout_state }
nodes:
  build:        { type: deterministic, outputs: [artifact_hash, symbols, sbom] }
  verify:       { type: deterministic, runs: [tests, store_lint, device_lab_low_mid_high, security_scan, upgrade_test] }
  internal:     { type: deterministic, steps: [upload_internal_track, testflight_internal] }
  approve:      { actor: human, authority: release_manager, requires: [evidence_bundle, store_forms_diff_reviewed] }
  submit:       { type: deterministic, steps: [play_staged_1pct, testflight_external, app_store_submit_phased] }
  watch:        { type: analysis, gates: [crash_free, anr, startup, auth_iap_push], steps: [1, 5, 20, 50, 100] }
  contain:      { type: deterministic, actions: [halt_rollout, kill_switch, ota_fix_if_js_only] }
terminals: { released: all_stages_ok, halted: gate_failure_contained, escalated: human_decision }
forbidden: [submit_without_approval, ota_for_native_or_permission_change, credentials_on_build_runner]
```

---

## 14. Anti-patterns (reject in review)

| Anti-pattern | Why it fails |
|---|---|
| Upload keystore/App Store keys on developer laptops or in repos | Key theft; account takeover |
| Manual console builds/submissions for releases | Unreproducible, unaudited |
| Build numbers set by hand | Collisions and rejected uploads |
| Submitting without device-lab results on Low-tier devices | Field crashes and ANRs |
| Using OTA to change native behavior, permissions or reviewed functionality | Store policy violation, crashes |
| Rolling out 100% at once | No containment |
| Privacy/Data safety forms edited ad hoc | Misdeclaration and rejection |
| Sharing one app record/credentials across variants | Blast radius and entitlement confusion |
| Ignoring store policy deadlines until rejection | Emergency releases |
| No kill switches/remote config for risky features | No mitigation after release |
| Symbols/mappings not uploaded before rollout | Unreadable crash reports |
| Single person holds store admin and release rights | Fraud/compromise risk |

---

## 15. Definition of done and checklists

### 15.1 New variant/platform pipeline DoD

- [ ] Separate app record, bundle ID, credentials, entitlements, push config, associated-domain files.
- [ ] Reusable workflow with frozen deps, pinned toolchains, generated version/build number, isolated release job.
- [ ] Signing via Play App Signing/upload key and cloud-managed iOS signing; secrets in KMS/secret store; expiry alerts.
- [ ] Pre-submit policy lint, device-lab gates (Low/Mid/High), upgrade tests, store pre-checks.
- [ ] Symbols/mappings/source maps uploaded automatically; SBOM, size/permission/entitlement diffs generated.
- [ ] Metadata and privacy declarations as code with CODEOWNERS review.
- [ ] Staged rollout/phased release configured with gates; kill switches and remote config tested; OTA policy (if RN) enforced.
- [ ] Dashboards, alerts and runbooks in place; evidence bundle produced.

### 15.2 Per-release checklist

- [ ] RC built from the tag; version/build verified; artifacts signed in the release job.
- [ ] All gates green on devices; waivers have owner/expiry.
- [ ] Store forms/entitlements diff approved by privacy/security; release notes reviewed.
- [ ] Rollout started at 1–5%; health reviewed at each stage; kill switch verified.
- [ ] Evidence bundle sealed; retrospective items logged.

### 15.3 Quarterly checklist

- [ ] Rotate store/API/signing credentials; review roles and access; test account-recovery procedures.
- [ ] Review store-policy changes and deadlines; update lint rules.
- [ ] Drill: halt a staged rollout, run a kill switch, publish an OTA rollback, perform an upload-key reset rehearsal in a sandbox account.
- [ ] Refresh device pool and tier thresholds from field data.

---

## Appendix A — fastlane sketches (verify action names for your fastlane version)

```ruby
# fastlane/Fastfile (Android)
platform :android do
  lane :release do |opts|
    gradle(task: "bundle", build_type: "Release", properties: { "versionCode" => ENV["BUILD_NUMBER"], "versionName" => opts[:version] })
    upload_to_play_store(track: "production", rollout: "0.01", aab: lane_context[SharedValues::GRADLE_AAB_OUTPUT_PATH],
                         json_key_data: ENV["PLAY_SERVICE_ACCOUNT_JSON"], skip_upload_metadata: false, release_status: "draft")
  end
  lane :promote_rollout do |opts| upload_to_play_store(track: "production", rollout: opts[:fraction], skip_upload_aab: true, json_key_data: ENV["PLAY_SERVICE_ACCOUNT_JSON"]) end
end

# fastlane/Fastfile (iOS)
platform :ios do
  lane :release do |opts|
    api_key = app_store_connect_api_key(key_id: ENV["ASC_KEY_ID"], issuer_id: ENV["ASC_ISSUER_ID"], key_content: ENV["ASC_KEY_P8"])
    increment_build_number(build_number: ENV["BUILD_NUMBER"])
    build_app(scheme: opts[:scheme], export_method: "app-store", export_options: { signingStyle: "automatic" }, xcargs: "-allowProvisioningUpdates")
    upload_to_testflight(api_key: api_key, skip_waiting_for_build_processing: false)
    upload_dsyms_to_crash_service
  end
  lane :submit do |opts|
    deliver(api_key: api_key, submit_for_review: true, automatic_release: false, phased_release: true, force: true)
  end
end
```

## Appendix B — `eas.json` and OTA channels (RN/Expo; verify options)

```json
{
  "cli": { "version": ">= 16.0.0", "appVersionSource": "remote" },
  "build": {
    "production": { "channel": "production", "autoIncrement": true, "env": { "APP_VARIANT": "market" } },
    "staging":    { "channel": "staging", "distribution": "internal", "env": { "APP_VARIANT": "market" } }
  },
  "submit": { "production": { "ios": { "ascAppId": "<id>" }, "android": { "track": "internal", "releaseStatus": "draft" } } }
}
```

OTA: `eas update --channel production --message "<commit/tag>"` with a **runtime version policy** tied to the native fingerprint; staged rollout percentage and rollback via republish; never publish updates that need native changes.

## Appendix C — Release workflow skeleton (GitHub Actions)

```yaml
name: mobile-release
on: { push: { tags: ["mobile-*/v*"] } }
permissions: {}
jobs:
  build-android:
    strategy: { matrix: { variant: [game, market, avatar] } }
    runs-on: ubuntu-24.04
    permissions: { contents: read, id-token: write, attestations: write }
    steps: [checkout, setup-jdk-gradle, verify-gradle-deps, tests, build-aab(no-signing), size+permission+16kb-checks, sbom, upload-artifacts]
  build-ios:
    strategy: { matrix: { variant: [game, market, avatar] } }
    runs-on: macos-26                          # Apple silicon, pinned Xcode via select
    permissions: { contents: read, id-token: write, attestations: write }
    steps: [checkout, select-xcode, generate-project, tests, archive(no-upload), entitlement+privacy-manifest-checks, sbom, upload-artifacts]
  device-lab:
    needs: [build-android, build-ios]
    steps: [run-low-mid-high-pool, collect-perf-and-vitals, gate]
  release:
    needs: device-lab
    environment: mobile-production            # required reviewers; separate runners; secrets only here
    steps: [download-artifacts, sign-and-upload(play-internal, testflight), upload-symbols, store-metadata-dry-run, await-approval, staged-submit, seal-evidence]
```

## Appendix D — Store policy lint checklist (automate where possible)

```text
Android: targetSdk ≥ Play floor · all .so 16 KB-aligned · Billing Library major current · foreground-service types declared · background location justification present ·
         permissions diff approved · Data safety matches dependency register · account deletion URL/in-app path present · App Links verified (assetlinks.json reachable)
iOS:     Xcode/SDK accepted · privacy manifests for app + SDKs · required-reason APIs declared · usage strings specific · background modes minimal ·
         Sign in with Apple when other social logins · account deletion path · IAP products configured · associated domains verified (AASA reachable) · export compliance answered
Both:    demo account + review notes · AI/UGC moderation disclosures · age rating reviewed · loot-box odds disclosure (if applicable) · release notes localized
```

## Appendix E — Support matrix template

```markdown
| Variant | Platform | Min OS | Distribution | Tracks/phases | OTA | Kill switches | Health thresholds |
| Market | Android | API 24+ | Play | internal→closed→prod staged | n/a / EAS | checkout provider, voice search | crash-free ≥ 99.5%, ANR < threshold |
| Market | iOS | iOS 18+ | App Store | TestFlight→phased | n/a / EAS | checkout provider | crash-free ≥ 99.5% |
```
