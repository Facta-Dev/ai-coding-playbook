# 09 — Realtime and offline sync

SSE, WebSocket, polling, and the offline outbox.

Playbook: `PLAYBOOK_DESKTOP_GPUI.md` §10.

## The principle

**Realtime is an enhancement, never a single point of failure.** Every
view and workflow functions correctly with SSE, with WebSocket, with the
polling fallback, or with polling only. A feature that only works with a
live WebSocket is a feature that breaks on a flaky corporate network — and
the corporate network is the common case for a desktop enterprise app.

## The transport-agnostic state machine

The realtime state lives in the view-model, not in the transport. The
transport reports events; the state machine decides what they mean.

```text
Disconnected → Connecting → Connected → Degraded → Reconnecting → Disconnected
```

- **Connected** — the transport is live; the events are authoritative.
- **Degraded** — the transport dropped and the polling fallback is
  running; the data may be stale.
- **Reconnecting** — the backoff is in progress.

The UI renders `Degraded` as `Offline` — the user sees that the data may
be stale, and the surface offers a refresh.

## The transports

| Transport | When it is used | Notes |
|-----------|-----------------|-------|
| SSE | The default | one-directional, works through HTTP proxies, reconnects cleanly |
| WebSocket | When the server pushes bidirectionally | the heartbeat detects a half-open connection |
| Polling | The fallback | a bounded interval with a jitter, and an ETag |

All three deliver the **same envelope**, so the state machine does not
know which one is running.

## The envelope

```text
{ v, id, type, at, data }
```

- `v` — the envelope version. A version the client does not understand is
  ignored, not misread.
- `id` — the event id. The client tracks the last id it applied, so a
  reconnect can ask for the gap.
- `type` — the event type.
- `at` — the server timestamp.
- `data` — the payload, validated against the shared schema.

The client **ignores an unknown event type** and keeps going. A new
server event must not break an old client.

## Reconnect, gap and dedup

- **Reconnect** uses exponential backoff with a jitter and a cap. A
  reconnect storm from every client at once is an outage amplifier.
- **The gap** between the last applied id and the current one is
  requested explicitly after a reconnect. A silent gap shows a stale list
  with no indication that it is stale.
- **Dedup** is by event id. The same event delivered twice (a
  reconnect race) is applied once.
- **Burst** — the client coalesces a burst of updates into one render.
  A hundred events in a frame are one frame.

## The outbox

The offline write path:

```text
the user acts
  │  the view-model emits the command
  ▼
the outbox (persisted)
  │  an OutboxEntry with an idempotency key
  ▼
the sync worker (tokio)
  │  POSTs it; on success the entry is removed
  │  on a retryable failure it is retried with a backoff
  │  on a conflict it is marked for review
  ▼
the server
```

The rules:

- **The outbox is persisted.** An action taken offline survives a crash
  and a restart.
- **Every entry carries an idempotency key.** A retried write is
  collapsed server-side; the client never double-applies it.
- **A conflict is a state, not a crash.** The entry is marked, the user is
  told, and the resolution is explicit.
- **The outbox is bounded.** An unbounded outbox on a permanently offline
  machine is a disk leak. The bound is enforced, and hitting it is a
  reported state.

## The ordering

Events are applied in id order per resource. A later event for the same
resource never overwrites a newer one, even when it arrives first — the
reordering happens in the state machine, not in the transport.
