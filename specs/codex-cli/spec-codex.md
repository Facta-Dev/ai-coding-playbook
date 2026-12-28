---
id: codex-kit-0001
title: Run the shared playbook workflow in Codex CLI
slice: codex-kit
status: in-progress
owner: engineering-productivity
---

# Codex CLI project installation

Teams using the Claude installer need the shared spec, test and review workflow
in Codex. The sixteen stack templates already carry project-specific AGENTS.md
instructions. The shared skills and agents currently target Claude discovery.

| Requirement | Acceptance criterion |
| --- | --- |
| FR-1. Install the shared development workflow in a project. | AC-1. Codex discovers the six SDD/TDD skills, recon, advisor and code-scout. A newly created AGENTS.md describes the workflow. |
| FR-2. Use the project offline after installation. | AC-2. Template references resolve locally, explicit-only skills retain their policy and agents inherit the session model. |
| FR-3. Coexist with an existing setup. | AC-3. Preview and check are read-only. A repeat install preserves project guidance, local edits and the Claude installation. |
