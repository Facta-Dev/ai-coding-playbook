# Data flows

Two flows, described hop by hop. Each hop names the **thread** it runs on
and the **trust boundary** it crosses.

## Flow 1 — the read path (a list surface)

```text
view (UI thread)
  │  dispatch: ProjectsVm::refresh
  ▼
view-model (UI thread, pure)
  │  emits UiStatus::Loading, then calls the read port
  ▼
port implementation (tokio runtime)
  │  SDK client → HTTPS
  ▼
server
  │  the response
  ▼
port implementation (tokio runtime)
  │  maps the response to the domain shape; maps an error to ErrorKind
  ▼
bounded channel  ────────────── the trust boundary ──────────────
  │
  ▼
view-model (UI thread, pure)
  │  applies the result → UiStatus::Ready | Empty | Forbidden | ...
  ▼
view (UI thread)
  │  renders the state
  ▼
GPUI frame
```

| Hop | Thread | Boundary |
|-----|--------|----------|
| view → view-model | UI | none — a typed command |
| view-model → port | UI | none — a port the view-model declares |
| port → SDK | tokio | **the network** — untrusted response |
| SDK → port | tokio | the network — untrusted input, validated by the shape |
| port → channel | tokio → UI | **the thread crossing** — bounded, cancellable |
| channel → view-model | UI | the crossing — a cancellation token stops a stale result |
| view-model → view | UI | none — the view reads pre-computed state |

**The rules this flow encodes:**

- The UI thread never awaits and never queries. The read happens on the
  tokio runtime; the result crosses over a bounded channel.
- The channel is bounded. An unbounded queue between the runtime and the
  UI thread is a memory leak with extra steps.
- A cancelled request leaves no partial state behind.
- The view renders; it does not decide. The `UiStatus` comes from the
  view-model.

## Flow 2 — the SDK/HTTP path (a write)

```text
view (UI thread)
  │  dispatch: a typed action carrying the payload
  ▼
action handler (UI thread)
  │  calls the view-model command
  ▼
view-model (UI thread, pure)
  │  validates locally, then calls the write port
  ▼
port implementation (tokio runtime)
  │  the SDK client: bearer token injection, the tenant header,
  │  the correlation id, the retry, the idempotency key
  ▼
server
  │  the response, or an error with a status and a body
  ▼
error mapper (tokio runtime)
  │  HTTP status + problem body → AppError
  ▼
bounded channel  ────────────── the trust boundary ──────────────
  │
  ▼
view-model (UI thread, pure)
  │  applies the outcome → UiStatus::Ready | Error | PolicyBlocked
  ▼
view (UI thread)
```

| Hop | Thread | Boundary |
|-----|--------|----------|
| view → action handler | UI | none — a typed action |
| action handler → view-model | UI | none — a typed command |
| view-model → port | UI | none — a port the view-model declares |
| port → SDK | tokio | **the network** — the token is attached here, nowhere else |
| SDK → error mapper | tokio | the network — the error body is untrusted input |
| error mapper → channel | tokio → UI | the crossing |
| channel → view-model | UI | the crossing |

**The rules this flow encodes:**

- **The token is attached in exactly one place** — the SDK client's request
  builder. It never reaches a view, a view-model, a log or a crash report.
- The retry is bounded and idempotency-aware. A retried write carries the
  same idempotency key, so the server can collapse the duplicate.
- The error mapper is the only place that reads the server's error body.
  Everywhere else sees an `AppError`.
- The deep-link path is a **third** entry into the same flow, and it is the
  untrusted one: a URI from another process goes through the strict parse,
  the scheme and host allowlist and the ID format check before it reaches
  the router. See the platform-boundary review.
