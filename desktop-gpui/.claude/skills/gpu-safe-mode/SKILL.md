---
name: "gpu-safe-mode"
description: "Diagnoses and fixes <app> GPUI startup failures - the Vulkan device error, the driver crash loop, the headless box with no GPU - by making the software-rasterizer path reachable and the watchdog able to boot into it."
division: client
---

# `<app>` GPU safe-mode skill

> Reusable workflow for making the `<app>` desktop app start on a machine
> whose GPU cannot run it. An agent invokes this skill; the requester
> supplies the failure, the skill supplies the safe-mode path.

## When to Activate

Activate this skill when the app fails to open a window, panics during
start-up, or crashes and restarts in a loop on a machine with a missing or
broken graphics driver - the headless CI box, a VM without a passthrough
device, a workstation with a stale driver.

Do NOT activate this skill when:

- The failure is a logic error inside the app rather than a graphics
  failure - use the debugging skill.
- The change is a driver or OS update - nothing in the repository fixes that.

## Core Principles

- **The GPU binary links but panics at runtime.** The failure is not a link
  error; it is the device initialization at startup. A test that only proves
  the binary links proves nothing about starting.
- **The software rasterizer is a supported path, not a fallback hack.** The
  app must boot into it deliberately, and the operator must be told it did.
- **The crash-loop guard exists for a reason.** The watchdog detects a
  main-thread stall or a repeated start-up crash and boots into the
  safe-mode path instead of looping forever.
- **The fast CLI flags never open a window.** `--version`, `--help` and
  `--doctor` answer before `Application::new()`, so a machine that cannot
  open a window can still be diagnosed.
- **The safe-mode path is observable.** The diagnostics bundle records
  whether the app booted in software mode and why.

## Rules

- The safe-mode decision is made before the GPU is initialized, and the
  reason is reported - never a silent fallback.
- The GPU-safe-mode state is visible in the UI and in the diagnostics
  bundle; a user on a software rasterizer must be able to tell.
- The watchdog's stall detection and the crash-loop counter are never
  disabled to make a start-up issue disappear.
- A start-up failure on a machine with no Vulkan device is a supported
  scenario, not an unsupported configuration.
- The fix lands in the shared boot path, not in the one screen that failed.
- Every claim about a driver or a Vulkan version carries a source or a
  `(verify)` marker.

## Research References

| Claim | Source | Year | Link |
|-------|--------|------|------|
| The GPU safe-mode requirement and the crash-loop guard | `PLAYBOOK_DESKTOP_GPUI.md` §15.2 | - | `PLAYBOOK_DESKTOP_GPUI.md` |
| The startup and safe-mode budget | `PLAYBOOK_DESKTOP_GPUI.md` §3.2 | - | `PLAYBOOK_DESKTOP_GPUI.md` |
| The headless test harness (a GPU-free path that must still pass) | ADR-0003 | - | `docs/adr/0003-headless-ui-tests-over-real-windows.md` |

## Output Format

```
Symptom: <the exact panic or error and the machine it happened on>
Diagnosis:
  <the failing stage: device init | window creation | watchdog | crash loop>
  <the evidence: the message, the driver, the environment>
Path taken:
  <the safe-mode decision point and the condition it took>
  <what the user sees instead>
  <what the diagnostics bundle records>
Fix:
  <file>:<line> — <the change>
Verification:
  cargo test --workspace --features ui → <result on the affected machine>
  cargo test --workspace → <result>   (the default gate stays green)
Open: <anything left>
```
