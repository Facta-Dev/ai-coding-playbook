# ADR 0003 - Minimal SPA without a framework

- **Status**: Accepted
- **Date**: 2026
- **Scope**: the application code shipped in the deploy kit

## Context

The `frontend/` kit ships a React 19 SPA with the MVVM split, a typed SDK
and an example feature. Every other client kit in this repository ships an
application as well.

This kit is a **deploy** kit. Its job is the pipeline that produces, seals,
renders, publishes and verifies a deployable artifact: the build config, the
artifact contract, the runtime config, the cache and header policy, the host
recipes, the workflows and the gates.

The shipped application exists to exercise exactly three behaviours the
deploy contract depends on:

1. the runtime-config load and the fail-fast boot on an invalid config;
2. the version polling and the non-blocking "new version available" prompt;
3. the dynamic-import failure recovery with its one-shot reload guard.

Anything beyond those three behaviours is application code that the
`frontend/` kit already owns and that would need its own maintenance.

## Decision

**The shipped SPA is plain TypeScript with no framework.** No React, no
router, no component model, no client SDK.

- `src/main.ts` is the boot sequence: fetch the config, validate it, mount
  the shell, start the version watcher.
- `src/config.ts` is the strict config schema and loader.
- `src/version.ts` is the version comparison and the watcher.
- `src/chunk-recovery.ts` is the one-shot reload guard.
- `src/styles.css` is the minimal stylesheet for the shell, the error state
  and the version banner.

The build has no framework plugin: `vite.config.ts` builds plain
TypeScript. The runtime dependencies are `vite` and `typescript` only.

## Alternatives considered

| Option                          | Why not                                                                                                                                                                |
| ------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| React, like the `frontend/` kit | The app layer belongs to `frontend/`. Copying it here duplicates the runtime-config loader, the version poller and the chunk-recovery logic, and the two copies drift. |
| A hand-written component model  | A framework with no framework: more code to maintain than the three behaviours need.                                                                                   |
| No application at all           | The artifact contract would be untested: the tests would assert a layout nothing produces.                                                                             |

## Consequences

- The kit ships no component model and no client SDK. A consumer who needs
  an application replaces `src/` with their own and keeps the contract:
  `dist/` layout, `config.json`, `version.json`, `_headers`, `_redirects`.
- The three behaviours above are the boundary. A fourth behaviour belongs in
  `frontend/`, not here.
- A reviewer comparing this kit with `frontend/` will see a framework
  difference. That difference is the point, and this ADR carries the
  argument.
- The duplication risk is real: if both kits grow the runtime-config loader,
  they will drift. The mitigation is this boundary - keep the SPA to the
  three behaviours and state it in `AGENTS.md` and `MEMORY.md`.
- The bundle is smaller, so the bundle budget in
  `PLAYBOOK_DEVOPS_FRONTEND.md` section 10 is trivially met. That is not
  evidence that a real application meets it.

## See also

- [ADR 0001 - Build once, configure at runtime](0001-build-once-configure-at-runtime.md)
- [Overview & Principles](../00-overview-and-principles.md)
