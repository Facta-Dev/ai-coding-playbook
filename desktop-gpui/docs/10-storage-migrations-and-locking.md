# 10 — Storage, migrations and locking

SQLite, the schema migrations, the caching, and the multi-process lock.

Playbook: `PLAYBOOK_DESKTOP_GPUI.md` §11.

## The store

SQLite in WAL mode, through `crates/services/src/sqlite_store.rs`.

- **WAL** — the readers do not block the writer, and the writer does not
  block the readers. A desktop app reads the cache while it writes the
  outbox.
- **The path comes from the platform adapter.** The XDG Base Directory spec
  on Linux, `~/Library/Application Support` on macOS, the Known Folders on
  Windows. The store never builds a path itself.
- **Foreign keys are on.** SQLite ships them off.
- **The busy timeout is set.** A write that contends with another process
  waits rather than failing immediately.

## The migrations

The migrations are pure, ordered, and irreversible-only-forward:

```text
0001_initial
0002_add_outbox
0003_add_policy_cache
...
```

The rules:

- **A migration is a pure function of the previous schema.** It never
  reads the clock, the network or the environment.
- **A migration runs in a transaction.** A migration that fails halfway
  leaves the schema where it was.
- **The schema version is in the database**, not in the code. The app
  compares the two at start-up and migrates before it serves anything.
- **A migration is never edited after it ships.** A schema change that
  needs a different migration gets a new one. Rewriting a shipped
  migration is how two installs end up with incompatible databases.
- **The downgrade is not supported.** A downgrade needs a restore, not a
  reverse migration.

## The cache

The cache is a **cache**, not a source of truth:

- The server is authoritative. The cache is a fast read of what the server
  already confirmed.
- Every cache entry carries the time it was written, so the surface can
  say "as of 3 minutes ago" instead of pretending it is current.
- A stale cache is served with the staleness reported, not hidden.
- The cache is bounded — an unbounded cache is a disk leak.

## The outbox

The outbox is the durable half of the offline path — see
[09 — Realtime and offline sync](09-realtime-and-offline-sync.md). Its
storage rules:

- Every entry carries an **idempotency key**, so a retried write is
  collapsed server-side.
- The entries are ordered by creation, and the sync worker processes them
  in that order.
- A conflict marks the entry; it does not discard it silently.

## The multi-process lock

Two instances of the app can run — the user launched it twice, or the
single-instance lock expired while the process was still alive. The file
lock in `crates/services/src/fs_lock.rs` is the OS-level advisory lock:

- The lock is taken **before** the window opens, so the second instance
  forwards its arguments and exits.
- The lock carries the process id, so a stale lock from a crashed process
  is released by the OS rather than blocking the app forever.
- The lock file lives in the platform's runtime directory, not in the
  data directory — a lock in the data directory would be backed up and
  restored with the data.
- The lock is **advisory**: it coordinates this app's instances, and it is
  not a security boundary against a hostile process.

## The corruption recovery

A corrupt database is a **reported state**, not a crash:

1. The store detects the corruption on open — the SQLite integrity check,
   or a failed migration.
2. The app renames the corrupt file (never deletes it — the user's data
   might be recoverable) and starts with a fresh database.
3. The app reports what happened, in the diagnostics bundle and in a
   visible notice. A silent reset loses the user's offline queue without
   telling anyone.

## What never happens on the UI thread

Every one of these is on the tokio runtime:

- the SQLite open and the migrations,
- the cache reads and the writes,
- the outbox sync,
- the lock acquisition.

The UI thread asks the store for the data it needs and renders the answer.
