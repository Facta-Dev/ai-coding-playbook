---
id: claude-kit-0001
status: draft
---
# Tasks — dual-provider launcher

| ID | AC | Test (path) | Implementation target | Depends | [P] | Status | Session |
|----|----|-------------|-----------------------|---------|-----|--------|---------|
| T-001 | AC-001, AC-002, AC-003, AC-008 | `install-user-kit.sh --self-test` (new harness) | `scripts/claude-kit/install-user-kit.sh` (self-test scaffold) | – | | [ ] | |
| T-002 | AC-001, AC-002 | same | `install-user-kit.sh` provider matrix + overlays; `kit/providers/*.json` | T-001 | | [ ] | |
| T-003 | AC-003, AC-004 | same | wrappers `kit/bin/*` + symlink installer + `--bin-dir` | T-002 | | [ ] | |
| T-004 | AC-004, AC-005 | same | exact-match migration in the Python merge | T-003 | | [ ] | |
| T-005 | AC-006, AC-007 | same | `--no-settings` and `--dry-run` paths | T-004 | | [ ] | |
| T-006 | AC-010 | same | idempotency assertions and state handling | T-005 | | [ ] | |
| T-007 | AC-011 | same + `configure-repo.sh --dry-run` | `bootstrap.sh`, `configure-repo.sh`, runbook `both` block | T-006 | [P] | [ ] | |
| T-008 | AC-009 | `kit_check.py --self-test`, `check-playbook-copies.sh --self-test`, grep | runbook, `PLAYBOOK_INSTALL.md`, `README.md`, `scripts/claude-kit/README.md`, `kit/CLAUDE.md`, `CHANGELOG.md`, `kit/VERSION` | T-007 | [P] | [ ] | |
| T-009 | AC-008, AC-009 | CI workflow | `.github/workflows/ci.yml` self-test step | T-008 | | [ ] | |
| T-010 | all | `spec-verify` | `specs/dual-provider-launcher/verify.md` | T-009 | | [ ] | |

Legend: each task is small (~≤ 1 hour), starts with a failing test, cites its
AC; `[P]` marks tasks safe to run in parallel (disjoint files). Mark `[x]`
only with a green run recorded. Commits cite the task ID (`T-007`).
