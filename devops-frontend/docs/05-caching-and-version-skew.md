# 05 - Caching and Version Skew

Two problems, one policy. The cache decides how long a browser keeps a file;
the version skew decides what happens when the browser keeps a file that the
server has moved on from.

## The cache policy

The full table is in [Artifact Layout](01-artifact-layout.md). The short
version:

- **hashed assets** are immutable for a year. The name changes when the
  content changes, so the file can never be stale;
- **the entrypoints** (`index.html`, `config.json`, `version.json`) are
  revalidated on every navigation. They are small, and they are the pointers
  to everything else;
- **the private areas** are `no-store` and `noindex`;
- the well-known files have a one-hour TTL.

A long-lived cache on an entrypoint strands the user on an old shell. A
mutable cache on a hashed asset wastes the CDN and can deliver a chunk the
current shell never references.

## Retention

**The previous N releases stay reachable** - for example the last five, or
fourteen days. A tab left open on an old shell must still be able to load a
lazy chunk it asks for later. Deleting the previous release's assets
immediately is the classic outage: the user's page loads, then a lazy route
404s.

Cleanup happens afterwards, by lifecycle rule, and it never touches the
current release.

## Purging

A release invalidates **only the entrypoints**: `/index.html`,
`/config.json` and `/version.json`. A wildcard purge would evict the hashed
assets that old tabs still need, turning a routine release into an outage
for exactly the users the retention rule exists to protect.

## The version poller

`src/version.ts` polls `/version.json` on **focus** and on **visibility
change** - not on a timer. A background tab does not need to know.

The comparison is a pure function, `decideAction(currentVersion, latest,
minApi)`, with three outcomes:

| Outcome         | When                                 | What the shell does   |
| --------------- | ------------------------------------ | --------------------- |
| `none`          | The running build is the current one | nothing               |
| `offer-refresh` | A newer version exists               | a non-blocking banner |
| `force-refresh` | The running build is below `minApi`  | reload immediately    |

The prompt is non-blocking: the user keeps working, and the refresh is
offered. A critical update (the backend already answered `upgrade-required`)
forces the refresh instead.

## Chunk-load recovery

`src/chunk-recovery.ts` handles the "Failed to fetch dynamically imported
module" symptom. On a failure it reloads **once**, guarded by a
`sessionStorage` flag, and reports the failure to the RUM sink. On a second
failure it surfaces the error instead of looping.

The guard is what makes this safe: an unguarded reload turns a transient
failure into an infinite refresh.

## API compatibility and skew

- Backend changes are **additive** within `/api/v1`.
- A breaking change gets `/api/v2` plus a deprecation window.
- The API contract for a consumer's client: the client sends its version
  (for example `X-Client: web/<version>`) and the backend may answer
  `upgrade-required`.

**What this kit ships:** the version comparison and the `minApi` force-refresh
in `src/version.ts`. It ships no API client and no request header: the
shipped SPA never calls the API, so the client half of this contract is the
consumer's to implement.

The ordering rule is in [Release & Rollout](08-release-and-rollout.md):
backend expand first, frontend second, backend contract last. A client on an
old shell must never meet a removed API.

## Service workers

Off by default. A service worker is a classic outage source: a stale worker
serves a stale shell. If the product needs offline, scope it narrowly,
version it with the release, never cache authenticated API responses, and
ship an unregister kill switch through the remote config.

## See also

- [Artifact Layout](01-artifact-layout.md)
- [Release & Rollout](08-release-and-rollout.md)
- [Observability](09-observability.md)
