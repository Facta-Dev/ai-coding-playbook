---
id: DEVOPS_CLI
version: 1.0.0
status: active
last_reviewed: 2026-11-19
review_cadence_days: 30
owner: cli + platform + security
depends_on: [MASTER, DEVOPS_INFRA, CLI, SECURITY, TESTS, AUDIT]
---

# PLAYBOOK_DEVOPS_CLI-codex.md — Shipping the CLI: npm, GitHub Releases, Homebrew, WinGet, Scoop, apt/rpm, Docker and update channels

<!-- Generated from PLAYBOOK_DEVOPS_CLI.md by generate-playbooks-codex.py. -->

> **Codex CLI** · [Catalog](../README-codex.md) · [Shared source](../../PLAYBOOK_DEVOPS_CLI.md)
>
> Use `codex-ollama` or `codex-openai`. Route `.github/workflows/**`, `scripts/**`, `dist/**`, `packaging/**` through `$recon` and record the applicable checks in `$spec-verify`.

How the Heimdall **command-line product** (`PLAYBOOK_CLI-codex.md`) is built for Linux,
macOS and Windows, signed, published to every distribution channel (**npm first**,
plus native-binary archives, Homebrew, WinGet, Scoop, Chocolatey, apt/dnf
repositories, Docker and an installer script), rolled out through **update
channels**, observed, contained and rolled back.

It specializes `PLAYBOOK_DEVOPS_INFRA-codex.md` (build once, sign, attest, SBOM, progressive
delivery, evidence). The CLI's design requirements come from `PLAYBOOK_CLI-codex.md` §12
(distribution, signing, updates) and §15 (build and release engineering); security
from `PLAYBOOK_SECURITY-codex.md` §11 (supply chain) and the CLI's own threat model
(`PLAYBOOK_CLI-codex.md` §10); evidence from `PLAYBOOK_TESTS-codex.md` §10 and `PLAYBOOK_AUDIT-codex.md` §8.

The rules that carry the whole file:

1. **Publish from CI only, with workload identity.** npm **trusted publishing (OIDC)** with
   provenance; no long-lived publish tokens; humans approve the release environment.
2. **One build per target, many channels.** The same signed binaries feed npm platform
   packages, GitHub Releases, Homebrew, WinGet, Scoop, apt/rpm and Docker.
3. **Packages contain exactly what we ship**: allowlisted files, no install scripts, no
   downloading binaries at install time; contents diffed on every release.
4. **Every artifact is signed and attested, and users can verify it** (npm provenance,
   `gh attestation verify`, cosign, Authenticode, Apple notarization, GPG-signed repos).
5. **Channels, not big bangs**: `canary` → `latest` → `stable`, staged rollout through a
   signed update manifest, with a min-supported-version gate coordinated with the backend.
6. **Rollback is by pointer, not by deletion**: move dist-tags, revert manifests, deprecate
   versions, pin updates; unpublishing is a last resort.
7. **Installers never need root** and never edit shell startup files silently.
8. **Verify on clean machines** (all three OSes, glibc and musl) before anything is promoted.
9. **Names are assets**: reserve package names and scopes across registries to block
   typosquatting.

> Verification note (as of 2026-11-19). **npm classic tokens were revoked** and the supported
> publishing path is **trusted publishing via OIDC** (generates provenance automatically from
> supported CI providers, including GitHub Actions); granular tokens are short-lived and
> limited **(verify current lifetimes)**; leaving a legacy token configured can bypass the
> stronger OIDC path, so remove it when trusted publishing is enabled; trusted-publisher
> settings that are never exercised may expire **(verify)**. Claude Code itself ships native
> per-platform binaries through a native installer, Homebrew, WinGet and npm, which is the
> reference pattern. Package-manager policies (Homebrew, WinGet moderation, Chocolatey review)
> change: re-verify at adoption. Thresholds are starting points.

---

## 1. Decisions up front (record each as an ADR)

| # | Decision | Recommendation | Rationale / alternatives |
|---|---|---|---|
| D1 | Primary channel | **npm** (`@heimdall/cli`) for developers and CI; native archives/installers for everyone else | Reach and `npx`/CI ergonomics |
| D2 | npm packaging | **Meta package + per-platform packages** via `optionalDependencies` (`@heimdall/cli-linux-x64`, `…-linux-x64-musl`, `…-darwin-arm64`, `…-win32-x64`, …) with `os`/`cpu`/`libc` fields and a tiny JS shim | No install scripts; no binary downloads at install |
| D3 | Publishing auth | **Trusted publishing (OIDC) from GitHub Actions**, environment `npm-publish` with required reviewers; no npm tokens in CI | Section 3 |
| D4 | Binary distribution | **GitHub Releases** archives per OS/arch + checksums + cosign signatures + SLSA provenance + SBOM | Canonical source for package managers |
| D5 | Package managers | **Homebrew (tap)**, **WinGet**, **Scoop** (bucket), Chocolatey optional, **apt/dnf repos** for Linux fleets, **Docker/GHCR** for CI | Section 5 |
| D6 | Installer script | Static script on the CDN: versioned, **checksum + signature verified**, user-space install, no sudo | Section 5.6 |
| D7 | Updates | **Signed update manifest** per channel on a CDN; staged rollout by cohort; admin mirror/pin/disable | `CLI` §12.3 |
| D8 | Signing | Windows Authenticode (cloud HSM/Azure Artifact Signing), macOS Developer ID + hardened runtime + notarization, Linux GPG repos + cosign | Section 4 |
| D9 | Runtime packaging | Single executable per target (Bun compile / Node SEA / Deno compile per `CLI` §1 D3) | Smoke-tested on clean VMs |
| D10 | Version/channels | SemVer; `canary`/`beta`/`stable` channels; npm dist-tags `next`/`latest`; build metadata in `--version` | Section 6 |
| D11 | Verification | Post-publish verification job installs from each channel on clean runners | Section 7 |
| D12 | Names | Reserve `@heimdall` scope/org on npm, matching names on PyPI/crates.io/Homebrew/WinGet/Docker Hub | Typosquat defense |

---

## 2. Targets and artifacts

### 2.1 Build matrix

| OS | Architectures | Notes |
|---|---|---|
| Linux | x64, arm64 × **glibc** and **musl** (Alpine) | Build on the oldest supported glibc baseline; musl artifact tested in Alpine |
| macOS | x64, arm64 (universal only if needed) | Developer ID signing, hardened runtime, notarization; ship in zip/pkg for notarization tickets |
| Windows | x64, arm64 | Authenticode signed; installer variants (zip portable, MSI for managed fleets) |

### 2.2 Artifact set per release

```text
hmd-<version>-<os>-<arch>[-musl].tar.gz|zip      signed binary archives
hmd-<version>-windows-<arch>.msi                 managed installer (optional)
hmd_<version>_<arch>.deb  hmd-<version>.<arch>.rpm   Linux packages (nfpm)
@heimdall/cli + @heimdall/cli-<platform> npm tarballs
ghcr.io/heimdall/cli:<version> (multi-arch, signed)
checksums.sha256, checksums.sha256.sig (cosign bundle), SBOM (CycloneDX), provenance attestations, release notes
update manifests: manifest/<channel>.json (signed)
```

---

## 3. npm publishing (trusted publishing, provenance)

### 3.1 Package design

* **Meta package** `@heimdall/cli`: `bin: { "hmd": "bin/hmd.js" }`; `bin/hmd.js` is a ~50-line shim that resolves and `exec`s the platform binary from the installed `optionalDependencies` package (using `process.platform`/`arch`/libc detection); no `postinstall`.
* **Platform packages** `@heimdall/cli-<os>-<arch>[-musl]`: contain only the signed binary + license + `package.json` with `os`, `cpu` and `libc` constraints; versions locked to the meta package (`"optionalDependencies": { "@heimdall/cli-linux-x64": "1.8.2", … }`).
* **`files` allowlist** in every package; `engines`, `license`, `repository`, `homepage`, `bugs`; `publishConfig: { "access": "public", "provenance": true }`.
* **No install scripts** (`preinstall/install/postinstall`) and no network calls at install; document `--ignore-scripts` compatibility.
* **Fallback**: if no platform package matches, the shim prints actionable guidance (download link, `brew`/`winget` commands) and exits non-zero (exit code per `CLI` §4.3).

### 3.2 Trusted publishing setup

1. Enable **trusted publishing** for each package on npm, binding it to the **GitHub repository + workflow file + environment** (`npm-publish`); exercise it promptly after configuration **(verify expiry rules)**.
2. In the repository: environment `npm-publish` with **required reviewers**, no secrets; the workflow job has `permissions: { id-token: write, contents: read }`.
3. **Remove all npm tokens** (org and repo secrets); require 2FA for the org; restrict publish to the trusted publisher; enable provenance enforcement where available.
4. Use a current npm CLI that supports OIDC publishing **(verify minimum version)**; pin it in the job.
5. Publish order: platform packages first, then the meta package; fail the release if any publish fails; never leave the meta package pointing at unpublished platform versions.

### 3.3 Tags, versions and lifecycle

| Concern | Rule |
|---|---|
| **dist-tags** | `canary` (every merge to main, optional), `next` (release candidates), `latest` (stable); `latest` moves only after post-publish verification |
| **Versions** | SemVer; prereleases `1.9.0-rc.1`; build metadata not used for npm; version = tag = binary `--version` |
| **Deprecation** | `npm deprecate @heimdall/cli@"1.8.2" "message"` for bad versions; **move `latest`** back to the last good version |
| **Unpublish** | Avoid (limited by npm policy and breaks consumers); only for secrets/malware cases with the incident process |
| **Provenance** | Published with provenance; documented verification (`npm audit signatures`, provenance badge) |
| **Contents audit** | CI runs `npm pack --dry-run --json` and **diffs the file list** against the allowlist; unexpected files fail the release; tarball scanned for secrets and size budgets |

---

## 4. Signing and attestations

| Target | Mechanism |
|---|---|
| **Windows** (exe/msi) | Authenticode with timestamp; key in **HSM/cloud signing** (e.g., Azure Artifact Signing); signing runs in an isolated, approval-gated job; SmartScreen reputation tracked |
| **macOS** (binary/pkg/zip) | Developer ID Application/Installer, **hardened runtime**, **notarization** (`notarytool`), staple pkg/dmg (bare binaries ride in notarized zips); arm64 binaries must be signed (at least ad-hoc) to run **(verify current Apple rules)** |
| **Linux packages/repos** | GPG-signed `.deb`/`.rpm` and repository metadata; key custody in KMS/HSM; public key published and pinned in install docs |
| **Archives/OCI** | **cosign keyless** signatures (OIDC identity of the release workflow), `checksums.sha256` signed |
| **Provenance** | GitHub artifact attestations / SLSA provenance for archives, packages and images |
| **SBOM** | CycloneDX per target including the bundled runtime (Bun/Node/Deno) and all dependencies |

Verification commands are published in the docs: `gh attestation verify`, `cosign verify-blob`, `npm audit signatures`, `rpm --checksig`, `gpg --verify`, Windows `Get-AuthenticodeSignature`, macOS `spctl --assess` / `codesign --verify`.

Post-build **runtime-toolchain smoke tests** are mandatory: some toolchain versions have produced binaries that fail after signing on specific OS/arch combinations, so every signed artifact is executed on a clean machine before publication **(verify toolchain changelogs)**.

---

## 5. Distribution channels

### 5.1 GitHub Releases (canonical)

Create the release as **draft** from the tag, upload all artifacts + signatures + SBOM + provenance, run verification, then publish; mark prereleases correctly; release notes generated from the changelog (reviewed); enable **immutable releases** if available **(verify)** so assets can't be replaced after publication.

### 5.2 Homebrew

* **Tap** `heimdall/homebrew-tap` with a formula (or cask for GUI-like installers); the release workflow computes SHA-256 from the signed archives and opens a PR (e.g., `brew bump-formula-pr` or a bump action); bottles built by CI for macOS arm64/x64 and Linux; `livecheck` configured.
* Formula installs the **notarized binary** and shell completions; `brew test` runs `hmd --version`; no network at install beyond the release URL.

### 5.3 WinGet (and Scoop/Chocolatey)

* **WinGet**: manifests (`installer`, `locale`, `version`) generated per release and submitted to the community repository by automation (`komac`/`wingetcreate`), with installer type `zip` (portable) or `msi`, SHA-256 from the signed artifact, `InstallerSwitches` for silent installs; track moderation status; fall back to update-manifest pinning if a bad version is live.
* **Scoop**: bucket repository with an auto-updating manifest (`checkver`/`autoupdate`).
* **Chocolatey**: optional; package built from the signed MSI/zip; moderation delays planned.

### 5.4 Linux repositories and packages

* Build `.deb`/`.rpm` with **nfpm**; publish to **apt/dnf repositories** hosted on object storage + CDN (aptly/reprepro/`createrepo_c`), metadata **GPG-signed**; channels as separate suites/repos (`stable`, `beta`); retain previous versions for pinning; document `apt`/`dnf` setup with the pinned key fingerprint.
* Optional **Snap/Flatpak** by ADR (sandbox constraints vs shell/terminal tooling).

### 5.5 Docker (CI usage)

Multi-arch image `ghcr.io/heimdall/cli` on a minimal base (distroless/static or Alpine for musl), non-root, read-only FS-friendly, signed, SBOM + provenance attached, tags `X.Y.Z`, `X.Y`, `latest` (stable only), digest-pinned examples in docs.

### 5.6 Installer scripts

* Hosted on the CDN at versioned URLs (`/install/<version>/install.sh`, `/install.ps1`); the script **detects OS/arch/libc, downloads the archive from GitHub Releases, verifies the SHA-256 and the cosign/minisign signature** (embedding the public key fingerprint), installs to a user-writable directory (`~/.local/bin`, `%LOCALAPPDATA%\Programs\hmd`), prints PATH instructions, **never uses sudo** and **never edits shell rc files silently**.
* Document the manual verify-then-install path; publish the script's SHA-256 in release notes; support `HMD_VERSION`, `HMD_CHANNEL`, `HMD_INSTALL_DIR` overrides and `--dry-run`.

### 5.7 Other ecosystems

If SDKs or ports exist (PyPI, crates.io, Go modules, NuGet), use each registry's trusted publishing/OIDC and provenance features, the same names/scopes policy, and the same signing/SBOM pipeline.

---

## 6. Update channels and rollout

* **Channels**: `canary` (internal/dogfood), `beta` (opt-in), `stable` (default); each has a signed manifest `manifest/<channel>.json` (version, per-platform URLs/hashes/sizes, `minSupportedVersion`, cohort percentage, notes, Ed25519 signature) (`CLI` Appendix H).
* **Staged rollout**: manifest `rollout.percent` increases over time; clients hash `installId` into a cohort; health gates (crash/error rates, update success, command error rates by version) control increases; auto-halt on regression.
* **Promotion**: `canary` → `beta` → `stable` is a **manifest change plus tag moves**, not a rebuild.
* **Backend coordination**: backend `upgrade-required` + `minSupportedVersion` in the manifest force migration off broken/insecure versions; deprecation windows documented per major.
* **Enterprise**: policy for `updates.disabled`, `pinnedVersion`, `channel`, `mirrorUrl`; offline bundles (archives + manifests + signatures + keys) for air-gapped sites.
* **Windows replacement**: the updater stages the new binary and swaps on next launch (a running exe cannot be overwritten).

---

## 7. Release pipeline (graph)

```yaml
graph: cli-release
version: 1
state: { version, tag, artifacts, signatures, sbom, provenance, verification, channel_state, rollout_percent }
nodes:
  build:        { type: deterministic, matrix: [linux-x64-glibc, linux-x64-musl, linux-arm64-glibc, linux-arm64-musl, darwin-x64, darwin-arm64, win-x64, win-arm64] }
  verify:       { type: deterministic, runs: [unit, contract, golden, pty_e2e_3os, security_corpus, update_tamper_tests, perf_budgets, docs_build] }
  sign:         { type: deterministic, runner: isolated_signing, steps: [authenticode, macos_sign_notarize, gpg_packages, cosign_keyless, attest, sbom] }
  smoke_clean:  { type: deterministic, matrix: clean_vms_per_os, steps: [install_from_archive, --version, doctor, pty_hello, uninstall] }
  approve:      { actor: human, authority: release_owner, requires: evidence_bundle }
  publish_npm:  { type: deterministic, auth: trusted_publishing_oidc, order: [platform_packages, meta_package], tag: next }
  publish_assets: { type: deterministic, steps: [github_release_draft_to_public, homebrew_pr, winget_pr, scoop_bump, apt_rpm_repos, docker_push, cdn_upload] }
  verify_channels: { type: deterministic, steps: [npm_install_clean, brew_install, winget_install, apt_install, docker_run, installer_script], gate: all_pass }
  promote:      { type: analysis, steps: [canary, beta_10pct, stable_10pct, 50pct, 100pct], gates: [crash_error_rates, update_success, command_error_rate_by_version] }
  seal:         { type: deterministic, output: evidence_bundle }
terminals: { released: all_channels_verified_and_stable_100, rolled_back: gate_failure_contained, escalated: human_decision }
forbidden: [publish_without_approval, publish_with_stored_token, promote_unverified_channel, bundle_unexpected_files]
```

**Post-publish verification** installs from each channel on clean runners, checks signatures/provenance, runs the smoke suite, and records results; `latest`/`stable` do not move until it passes.

---

## 8. Quality gates specific to CLI delivery

| Gate | Source |
|---|---|
| Three-OS matrix incl. musl, terminal matrix subset, PTY e2e | `CLI` §14 |
| Escape-sequence injection corpus, path traversal, command-injection, secrets-in-logs | `CLI` §10, §14 |
| Update tamper/downgrade tests; manifest signature verification | `CLI` §12.3 |
| Startup/render/memory budgets | `CLI` §11 |
| Package contents audit, size budgets, license report, SBOM completeness | this file §3.3, §4 |
| Install/upgrade/uninstall tests per channel; PATH behavior | this file §7 |
| Docs and command reference generated from the command registry; completions included | `CLI` §4.5 |
| Backend compatibility (min API version, `upgrade-required` flows) | `BACKEND` contract tests |

---

## 9. Containment and rollback

| Situation | Action |
|---|---|
| **Defective release (non-security)** | Halt rollout (manifest percent 0); **move `latest`/`stable` to the last good version**; `npm deprecate` the bad version; revert Homebrew/Scoop PRs; pin via manifest; patch release |
| **Security issue/malware suspicion** | Kill switch (policy/remote config), manifest pin + `minSupportedVersion`, **unpublish only if necessary** (secrets/malicious content), revoke/rotate credentials, publish advisory (GitHub Security Advisory/CVE), notify users and package-manager maintainers; evidence preserved |
| **Compromised npm/maintainer account or workflow** | Disable trusted publisher binding, rotate org owners/2FA, audit releases/provenance, re-publish clean versions, report to registry security; verify all channels |
| **Signing key/identity compromise** | Revoke certificates/keys, rotate keys and repo signing keys, publish new fingerprints, re-sign supported versions |
| **WinGet/Chocolatey stuck on a bad version** | Rely on update-manifest pin and `minSupportedVersion`; submit corrected manifest/removal; communicate |
| **Backend incompatibility** | `upgrade-required` with guidance; compatibility shim or backend rollback; fast CLI patch |

Rehearse containment each release train in staging channels; measure time to contain.

---

## 10. Security and compliance

* **Account hardening**: npm org with hardware-key 2FA, minimal owners, trusted publishing only, no tokens; GitHub org protections (branch rules, CODEOWNERS on workflows, protected environments); package-manager accounts with 2FA; domain/DNS for the CDN protected by registrar lock.
* **Workflow hardening** (`DEVOPS` §4.3): `permissions` default-deny, pinned actions by SHA, no `pull_request_target`, separate signing runners, cache isolation, secret scanning of artifacts.
* **Supply chain** (`SECURITY` §11): lockfile + frozen installs, `--ignore-scripts`, dependency cooldown, SCA/SBOM, minimal dependency tree, provenance verification of critical dependencies, reproducible-build checks for binaries on a schedule.
* **Typosquat defense**: reserve similar names across registries, monitor new packages with confusable names, document the **only** official install commands.
* **Evidence bundle** (`DEVOPS` §8): per release — artifact hashes, signatures, provenance, SBOM, test/PTY/security reports, package-content diff, channel verification results, approvals, rollout log.
* **CRA**: a distributed CLI is a product with digital elements for EU purposes (confirm with counsel); vulnerability disclosure policy, SBOM and security-update delivery via channels are pipeline outputs; reporting obligations apply from 2026-09-11 and most others from 2027-12-11.

---

## 11. Observability and adoption metrics

* **Adoption**: downloads per channel/OS/arch (registry stats, release assets, package-manager stats), **active versions** (opt-in telemetry), update success and time-to-adopt, install failures by OS/libc.
* **Quality**: crash/error rates per version (opt-in), command error rates by exit code, startup time p50/p95, doctor failures.
* **Security**: provenance verification adoption, unsigned-artifact reports, advisory response time.
* **Release health dashboard** with markers per channel/percentage; alerts to the CLI on-call; runbooks linked.

---

## 12. Working with Codex CLI and automation

* Agents author workflows, nfpm/Homebrew/WinGet templates, install scripts and release notes via PRs; **publishing and signing run only in protected, human-approved jobs**; agents never hold npm/signing credentials.
* Skills: `cli-release-readiness` (compile evidence, check package-content diff, verify signatures), `package-contents-audit`, `install-script-review` (verification steps, no-sudo, no rc edits), `channel-verification-report`, `new-cli-channel` (add a channel with signing/verification).
* Use the feature-delivery graph with the **security fan-out** (`MASTER` §6.1–§6.2) for changes to signing, installers, updater, manifests and workflows.

---

## 13. Anti-patterns (reject in review)

| Anti-pattern | Why it fails |
|---|---|
| Long-lived npm tokens in CI (or tokens coexisting with OIDC) | Credential theft; bypass of stronger path |
| `postinstall` scripts or downloading binaries at install time | Supply-chain risk; breaks `--ignore-scripts` |
| Publishing from laptops; publishing without approval | Unreviewed, unauditable releases |
| Unsigned binaries or missing provenance/SBOM | No verification; policy engines reject |
| Moving `latest`/`stable` before post-publish verification | Broken installs for everyone |
| Unpublishing as the normal rollback | Breaks dependents; policy limits |
| `curl | sh` installers without checksum/signature, with `sudo`, or editing rc files | Trust and safety failure |
| Different binaries per channel (rebuilds) | Unverified bytes |
| Bundling unexpected files in packages | Secret/IP leakage |
| One package for all platforms with a giant payload | Slow installs, no platform constraints |
| No reserved names across registries | Typosquatting |
| No min-version gate/`upgrade-required` | Old broken clients linger |

---

## 14. Definition of done and checklists

### 14.1 New channel DoD

- [ ] Artifacts derive from the signed build matrix; checksums/signature/provenance/SBOM linked.
- [ ] Automation (PR/publish) with scoped credentials in protected environments; no long-lived tokens where federation exists.
- [ ] Post-publish verification job installs and smoke-tests from the channel on clean runners.
- [ ] Rollback procedure documented and rehearsed; kill switch/manifest pin works.
- [ ] Docs list the official install command, verification steps and uninstall.

### 14.2 Per-release checklist

- [ ] Version/tag consistent across binary, packages, manifests, docs.
- [ ] Three-OS (incl. musl) tests, PTY e2e, security corpus, update-tamper tests green; budgets met.
- [ ] Package contents audit clean; secrets scan clean; license report/SBOM complete.
- [ ] Signing/notarization verified on artifacts; signatures verified on clean machines.
- [ ] Approval recorded; npm trusted publishing job succeeded; all channels verified before promotion.
- [ ] Rollout percentages and health gates configured; evidence sealed.

### 14.3 Quarterly checklist

- [ ] Rotate signing/repository keys per policy; review npm/GitHub org owners and 2FA; audit trusted-publisher bindings.
- [ ] Re-verify package-manager policies and moderation timelines; refresh install docs.
- [ ] Rehearse malicious-version containment and key-compromise runbooks.
- [ ] Review typosquat monitoring and reserved names.

---

## Appendix A — npm trusted publishing workflow (sketch; verify action/CLI versions)

```yaml
name: publish-npm
on: { workflow_dispatch: { inputs: { version: { required: true } } } }
permissions: {}
jobs:
  publish:
    runs-on: ubuntu-24.04
    environment: npm-publish                     # required reviewers
    permissions: { contents: read, id-token: write }
    steps:
      - uses: actions/checkout@<sha>
      - uses: actions/setup-node@<sha>
        with: { node-version: 24, registry-url: "https://registry.npmjs.org" }
      - run: npm install -g npm@<min-version-with-oidc>        # pin; OIDC publishing requires a current npm
      - uses: actions/download-artifact@<sha>                   # signed binaries from the build/sign jobs
        with: { name: cli-platform-packages, path: packages }
      - run: ./scripts/audit-package-contents.sh               # npm pack --dry-run diff vs allowlist; secrets scan
      - run: for p in packages/platform/*; do (cd "$p" && npm publish --provenance --access public --tag next); done
      - run: (cd packages/meta && npm publish --provenance --access public --tag next)
      # no NODE_AUTH_TOKEN anywhere: authentication is the OIDC trust relationship
```

## Appendix B — Package layout (meta + platform)

```text
packages/meta/package.json
  { "name": "@heimdall/cli", "version": "1.9.0", "bin": { "hmd": "bin/hmd.js" }, "files": ["bin/hmd.js", "LICENSE", "README.md"],
    "optionalDependencies": { "@heimdall/cli-linux-x64": "1.9.0", "@heimdall/cli-linux-x64-musl": "1.9.0", "@heimdall/cli-darwin-arm64": "1.9.0", "@heimdall/cli-win32-x64": "1.9.0" },
    "engines": { "node": ">=20" }, "publishConfig": { "access": "public", "provenance": true } }
packages/platform/cli-linux-x64-musl/package.json
  { "name": "@heimdall/cli-linux-x64-musl", "version": "1.9.0", "os": ["linux"], "cpu": ["x64"], "libc": ["musl"], "files": ["bin/hmd", "LICENSE"] }
bin/hmd.js (shim): resolve platform package → require.resolve → spawn the binary with inherited stdio; propagate exit code and signals; print fallback guidance if missing.
```

## Appendix C — Homebrew formula template

```ruby
class Hmd < Formula
  desc "Heimdall command-line interface"
  homepage "https://heimdall.example/cli"
  version "1.9.0"
  on_macos do
    on_arm   { url "https://github.com/heimdall/cli/releases/download/v1.9.0/hmd-1.9.0-darwin-arm64.tar.gz"; sha256 "<sha>" }
    on_intel { url "https://github.com/heimdall/cli/releases/download/v1.9.0/hmd-1.9.0-darwin-x64.tar.gz";   sha256 "<sha>" }
  end
  on_linux do
    on_arm   { url "https://github.com/heimdall/cli/releases/download/v1.9.0/hmd-1.9.0-linux-arm64.tar.gz"; sha256 "<sha>" }
    on_intel { url "https://github.com/heimdall/cli/releases/download/v1.9.0/hmd-1.9.0-linux-x64.tar.gz";   sha256 "<sha>" }
  end
  def install; bin.install "hmd"; generate_completions_from_executable(bin/"hmd", "completion"); end
  test { assert_match version.to_s, shell_output("#{bin}/hmd --version") }
end
```

## Appendix D — Installer script skeleton (verification and safety rules)

```sh
#!/bin/sh
set -eu
VERSION="${HMD_VERSION:-<pinned-at-release>}"; CHANNEL="${HMD_CHANNEL:-stable}"; DIR="${HMD_INSTALL_DIR:-$HOME/.local/bin}"
os=$(uname -s | tr A-Z a-z); arch=$(uname -m); libc=glibc; (ldd --version 2>&1 | grep -qi musl) && libc=musl
url="https://github.com/heimdall/cli/releases/download/v${VERSION}/hmd-${VERSION}-${os}-${arch}-${libc}.tar.gz"
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
curl -fsSL "$url" -o "$tmp/hmd.tgz"; curl -fsSL "$url.sha256" -o "$tmp/hmd.sha256"; curl -fsSL "$url.sig" -o "$tmp/hmd.sig"
( cd "$tmp" && sha256sum -c hmd.sha256 )                                   # integrity
cosign verify-blob --certificate-identity-regexp '<release workflow identity>' --certificate-oidc-issuer https://token.actions.githubusercontent.com \
       --bundle "$tmp/hmd.sig" "$tmp/hmd.tgz"                              # authenticity (or minisign with the embedded public key)
mkdir -p "$DIR" && tar -xzf "$tmp/hmd.tgz" -C "$DIR" hmd && chmod 0755 "$DIR/hmd"
echo "Installed to $DIR/hmd. Add it to PATH if needed. Verify: hmd --version"   # never edits rc files; never uses sudo
```

## Appendix E — apt repository layout and signing (sketch)

```text
repo/
  dists/stable/main/binary-amd64/Packages(.gz) · Release · Release.gpg · InRelease      (GPG-signed with the repository key from KMS/HSM)
  pool/main/h/hmd/hmd_1.9.0_amd64.deb
install docs: curl -fsSL https://pkg.heimdall.example/key.gpg | gpg --dearmor -o /etc/apt/keyrings/heimdall.gpg   (publish and pin the fingerprint)
              echo "deb [signed-by=/etc/apt/keyrings/heimdall.gpg] https://pkg.heimdall.example stable main" | tee /etc/apt/sources.list.d/heimdall.list
```

## Appendix F — Malicious/defective version runbook (CLI)

```text
1. Declare incident; freeze publishes. 2. Set manifest rollout to 0% and pin minSupportedVersion/known-good; flip kill switch via policy/remote config if needed.
3. Move npm latest to last good; npm deprecate bad version(s); revert Homebrew/Scoop; submit WinGet correction/removal; remove or mark GitHub release assets.
4. If security-sensitive: rotate credentials/keys, disable trusted publisher binding until audit completes, publish advisory (GHSA/CVE), notify package-manager maintainers.
5. Verify clean install from every channel; publish patched version; postmortem with gate improvements.
```

## Appendix G — Support matrix template

```markdown
| Channel | OS/arch | Install command | Signature/verification | Update path | Owner | Rollback |
| npm | all | npm i -g @heimdall/cli | provenance | npm update / self-update | cli | move latest, deprecate |
| Homebrew | macOS/Linux | brew install heimdall/tap/hmd | notarized binary | brew upgrade | cli | revert formula |
| WinGet | Windows | winget install Heimdall.hmd | Authenticode | winget upgrade | cli | manifest fix + update pin |
| apt/dnf | Linux | repo + install | GPG | package manager | platform | pin version |
| Docker | any | docker run ghcr.io/heimdall/cli | cosign | pull | cli | tag pin |
```
