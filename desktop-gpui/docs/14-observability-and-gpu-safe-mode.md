# 14 — Observability and GPU safe mode

The structured logs, the crash recovery, and the safe-mode boot.

Playbook: `PLAYBOOK_DESKTOP_GPUI.md` §15.

## The structured logging

Every log line is a structured record, not a formatted string:

```text
{ ts, level, target, msg, correlation_id, tenant_id?, user_id?, err?, fields }
```

- The **correlation id** ties the client's line to the server's log. It
  travels in the `X-Correlation-Id` header and is attached to every
  request the app makes.
- The **tenant id** and the **user id** are present when the request
  context has them, and absent otherwise. A log line never carries a
  token, a password or an unredacted body.
- The **level** is meaningful: `error` is an action is needed, `warn` is
  an unexpected but handled condition, `info` is a lifecycle event.

### The targets

| Target | Carries |
|--------|---------|
| `app` | the lifecycle: start, window open, window close |
| `ui` | the render and the action dispatch |
| `net` | the requests: the method, the path, the status, the duration |
| `store` | the SQLite operations and the migrations |
| `policy` | the policy loads and the lock decisions |
| `updater` | the update checks and the verification results |
| `sync` | the realtime state machine transitions |

### The rotation

The log files rotate by size and by count, and the old ones are removed.
An unbounded log directory is a disk leak on a machine nobody maintains.

### The OTLP export is opt-in

The tracing subscriber can export over OTLP, but only when the policy
enables it and the endpoint is on the allowlist. The export carries the
same redacted records as the file log.

## The crash recovery

A desktop app crashes. The next launch must not be a crash loop.

- **The crash counter** is persisted, outside the app's data directory
  (so a corrupt data directory does not lose it).
- **The crash-loop guard** counts the crashes in a window. Past the
  threshold, the app boots into the **safe-mode path** instead of the
  normal one.
- **The safe-mode path** is deliberately minimal: no GPU, no heavy
  rendering, and the fast CLI flags still work.
- **The recovery is reported.** The app says what happened and how to
  leave the safe mode. A silent degraded start is worse than a visible
  one.

## The watchdog

The watchdog watches the main thread:

- It samples the frame time. A frame that exceeds the stall threshold
  repeatedly is a stall.
- The stall is **reported** with the duration and the last action, so the
  diagnostics bundle names the operation that blocked.
- The watchdog must never be disabled to make a start-up issue disappear.

## The GPU safe mode

**The GPU binary links on a box with no GPU and panics at runtime.** The
device initialization fails; the panic happens after the link succeeded.
A test that only proves the binary links proves nothing about starting.

So the safe-mode path is a first-class feature:

```text
the app starts
  │  the CLI flags are answered BEFORE Application::new()
  ▼
the safe-mode decision
  │  is the GPU usable?  (the device probe)
  │  is the crash counter over the threshold?
  ▼
either the normal GPUI boot, or the software rasterizer
```

The rules:

- The decision is made **before** the GPU is initialised, and the reason
  is reported — never a silent fallback.
- The safe-mode state is **visible** in the UI and in the diagnostics
  bundle. A user on a software rasterizer must be able to tell.
- The safe-mode path stays within the startup budget. The software
  rasterizer is slower; it must not hang.
- The fast CLI flags (`--version`, `--help`, `--doctor`, `--disable-gpu`)
  never open a window, so a machine that cannot open one is still
  diagnosable.

`GPUI_DISABLE_GPU=1` forces the software path — the environment variable
that support asks the user to set.

## What the diagnostics bundle reports

The bundle names the failure the user actually had: the GPU, the driver,
the display protocol, whether the app booted in the software rasterizer,
the crash counters, and the last frame that stalled. That is the
difference between a support ticket that is answered and one that is
guessed at.
