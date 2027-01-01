# Verify register

Every dated or version-specific claim used by the playbook set is registered
here with an owner, a source and a re-check date. `scripts/playbook-lint.py`
does not verify external facts; it verifies that this register exists and that
the playbooks it points at do.

Status values: `open`, `confirmed`, `changed`, `retired`.

| ID | Claim | Source | Owner | Due | Status |
| --- | --- | --- | --- | --- | --- |
| V-CLAUDE-1 | Claude Code docs baseline v2.1.309+; native binaries since v2.1.113 | Claude Code docs / `claude --version` | engineering-productivity | 2026-12-15 | open |
| V-CLAUDE-2 | Agent teams are experimental and disabled by default; `/goal`, `/loop`, `/schedule`/routines and dynamic workflows are current or beta | Claude Code docs | engineering-productivity | 2026-12-15 | open |
| V-CLAUDE-3 | `onFailure: "block"` on policy hooks is available since v2.1.295 | Claude Code hooks docs | engineering-productivity | 2026-12-15 | open |
| V-RN-1 | React Native 0.88 (Oct 2026), Expo SDK 58, Hermes V1 default since 0.84 | RN / Expo release notes | client-platform | 2027-01-15 | open |
| V-ANDROID-1 | Android 17 (API 37) released June 2026; Play target API 36 from 2026-08-31; Compose 1.12 needs compileSdk 37 + AGP 9.1.1; Navigation 3 1.0; AndroidX minSdk 24; 16 KB page-size enforcement dates | Android / Play docs | client-platform | 2027-01-15 | open |
| V-IOS-1 | Xcode 27.2 / Swift 6.4.x; iOS 27 (Sep 2026); App Store floor Xcode 26 since 2026-04-28 | Apple release notes | client-platform | 2027-01-15 | open |
| V-QT-1 | Qt 6.12 LTS (2026-09-30); 6.8 LTS supported to Oct 2029 | Qt release schedule | client-platform | 2027-03-31 | open |
| V-CHROME-1 | MV3 only; WXT recommended; Plasmo in maintenance mode | Chrome extension docs | client-platform | 2027-01-15 | open |
| V-JAVA-1 | Jakarta EE 11 current; EE 12 Core Profile target Q4 2026, Web/Platform Q1–Q2 2027; JDK 25 LTS | Jakarta EE / OpenJDK roadmaps | backend-platform | 2027-03-31 | open |
| V-SEC-1 | OWASP Top 10:2025 (SSRF merged into Broken Access Control; Supply Chain Failures added) | OWASP | security | 2027-02-15 | open |
| V-REG-1 | EU CRA reporting from 2026-09-11, most obligations 2027-12-11; ISO 9001:2026 published 2026-09-16, transition to 2029-09-30 | EU / ISO; confirm with counsel | compliance | 2027-02-15 | open |
| V-AVATAR-1 | Ready Player Me shut down 2026-01-31; no vendor lock-in for avatars | Vendor announcement | client-platform | 2027-01-15 | open |
| V-ELECTRON-1 | Electron 45 is the latest stable major (Chromium 156, Node.js 24), released 2026-10-20 | Electron release notes / `PLAYBOOK_DESKTOP_ELECTRON.md` verification note | client-platform | 2027-03-31 | open |
| V-ELECTRON-2 | Electron supports the latest three stable majors (45/44/43 today); a new major ships every 8 weeks; Electron 44+ requires macOS 13 or later | Electron release schedule / `PLAYBOOK_DESKTOP_ELECTRON.md` verification note | client-platform | 2027-03-31 | open |
| V-ELECTRON-3 | Electron 44 added `net.WebSocket` (WHATWG-compatible main-process client on Chromium's network stack) and starts the main process from an embedded Node startup snapshot on all platforms; ASAR integrity is macOS since Electron 16 and Windows since 30, unavailable on Linux; fuses (`RunAsNode`, `NODE_OPTIONS`, inspect args, `EnableCookieEncryption`, `EnableEmbeddedAsarIntegrityValidation`, `OnlyLoadAppFromAsar`) are flipped before signing and verified from the packaged output | Electron docs / `PLAYBOOK_DESKTOP_ELECTRON.md` §12.3 | client-platform | 2027-03-31 | open |
| V-BLUEPRINT-1 | The blueprint skill and its two agents are adapted from Enrique Rocha's "The Architect" (MIT, upstream github.com/soyenriquerocha/the-architect — tracked as the maintained fork Facta-Dev/the-architect); no shape/runtime/capability corpora and no pins were copied — every version resolves live via `stack-researcher`, and CREDITS.md carries the MIT notice | the-architect LICENSE + `kit/skills/blueprint/CREDITS.md` | architecture | 2027-01-15 | open |
| V-MCP-1 | MCP protocol revision 2026-07-28 is the stable surface `PLAYBOOK_MCP_CODE_MODE_RUST.md` targets; 2025-11-25 is the compatibility layer behind a flag with an EOL date | MCP specification / modelcontextprotocol.io (verify against the published revision) | backend-platform | 2027-03-31 | open |
| V-MCP-2 | `rmcp` is pre-1.0/beta and implements the 2026-07-28 surface; the gateway does not depend on legacy HTTP+SSE; Code Mode token/accuracy figures are vendor-reported, not measured by this repository | rmcp docs + vendor reports (verify per release) | backend-platform | 2027-03-31 | open |
| V-INFRA-1 | Kubernetes 1.36 (April 2026) is the latest minor, Gateway API v1.5 is current and ingress-nginx is in maintenance with a migration deadline of 2026-03-24; add-on versions (Argo CD, Flux, Kyverno, KEDA, cert-manager) are not pinned by the playbook | Kubernetes release notes / Gateway API docs (verify before pinning) | backend-platform | 2027-03-31 | open |
| V-CODEX-1 | kit 1.13.0 codex kit: agents/skills/templates/launchers registered in `kit/codex/` + `scripts/codex-kit/`, the installers dry-run-clean in a sandboxed home, test_install-codex.py 15/15 | [verify-register-codex.md](verify-register-codex.md) + `scripts/codex-kit/test_install-codex.py` | engineering-productivity | 2027-03-31 | open |
