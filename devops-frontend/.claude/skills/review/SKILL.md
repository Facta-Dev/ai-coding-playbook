---
name: review
description: "Runs the <app> deployment pre-landing checklist - the nine contract rules, the artifact contract, the cache policy, the header policy, the credential model, the supply chain and the gate hygiene - producing a severity-ranked verdict against `make ci`."
division: core
---

# <app> Review

A reusable pre-landing review checklist for the `<app>` web deployment. An agent invokes this skill; the agent supplies the contextual judgement, the skill supplies the deterministic procedure. Seven fixed categories are walked in the same order every time: contract rules, artifact contract, cache policy, header policy, credential model, supply chain, and gate hygiene. The output is raw structured prose with a verdict, never a fenced block.

## When to Activate

- Before landing any change under `src/`, `public/`, `deploy/`, `scripts/`, `tests/` or the workflows.
- Whenever a request asks for a "review", a "gate check" or a "pre-landing pass".
- A pull request touches the runtime config, the header rules, the cache policy, a host recipe or the pipeline.
- A follow-up review after fixes from a prior `/review` pass.

Do not activate for documentation-only changes with no source edits. This skill COMPLEMENTS the `code-reviewer` core agent rather than replacing it: the agent reasons freely about intent and tradeoffs, while this skill walks the same seven categories in the same order every time.

## Core Principles

- **Checklist, not judgement.** Seven fixed categories, always in this order: contract rules, artifact contract, cache policy, header policy, credential model, supply chain, gate hygiene.
- **One artifact, many environments.** A per-environment rebuild, or a build-time value that differs per environment, is a BLOCK.
- **The artifact contract is the product.** Every path class has one cache policy, and `index.html`, `config.json` and `version.json` are revalidated.
- **The browser is untrusted.** A secret in the bundle or the runtime config, or a host SDK imported by `src/`, is a BLOCK.
- **Credentials are federated.** A stored long-lived deploy credential is a BLOCK.
- **Gates are green.** A change that leaves `make ci` red, or a residual placeholder, or a secret in the tree, is a BLOCK.

## Rules

- No fabricated data: do not invent file paths or line numbers. If a file was not read this session, list it under "not reviewed" instead of guessing.
- Every claim needs a source: a finding cites the file and line actually read, or it is tagged "unverified".
- No code-fenced final output where raw output is expected: the verdict is raw structured prose.
- Read each touched file before reporting on it; unread files are listed separately.
- BLOCK only on a real finding: a contract violation, a cache-class mismatch, a missing security header, a secret, a stored credential, an unpinned action, or a red gate.
- WARN on style-grade issues: a thin but present justification, a duplicated constant that belongs in the template, a test that could assert more precisely.
- APPROVE only when all seven categories show no BLOCK-level finding.

## Research References

Provenance table - every claim in a finding needs a row.

| claim | source | year | link |
| --- | --- | --- | --- |
| The nine rules and the anti-patterns | `PLAYBOOK_DEVOPS_FRONTEND.md` | 2026 | local file |
| The canonical header and cache policy | `public/_headers` | 2026 | local file |
| The enforced host-portability wall | `eslint.config.mjs` | 2026 | local file |
| The sealed artifact contract | `tests/unit/artifact-contract.test.ts` | 2026 | local file |
| The credential model and the OIDC trust | `PLAYBOOK_DEVOPS_FRONTEND.md` section 4, `PLAYBOOK_CLAUDE_CODE_PART3.md` | 2026 | local file |
| The gate commands and what each one proves | `Makefile`, `package.json` | 2026 | local file |

## Output Format

Raw structured prose - not a code fence:

```
### <app> review - pre-landing checklist

Gate: make ci (typecheck + lint + test + build)

Findings:
- [BLOCK|WARN] contract-rules @ <file>:<line> - <what> | fix: <suggestion>
- [BLOCK|WARN] artifact-contract @ <file>:<line> - <what> | fix: <suggestion>
- [BLOCK|WARN] cache-policy @ <file>:<line> - <what> | fix: <suggestion>
- [BLOCK|WARN] header-policy @ <file>:<line> - <what> | fix: <suggestion>
- [BLOCK|WARN] credential-model @ <file>:<line> - <what> | fix: <suggestion>
- [BLOCK|WARN] supply-chain @ <file>:<line> - <what> | fix: <suggestion>
- [BLOCK|WARN] gate-hygiene @ <file>:<line> - <what> | fix: <suggestion>

Not reviewed (not read):
- <file>

Verdict: APPROVE | WARN | BLOCK
```
