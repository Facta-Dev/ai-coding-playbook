// <app> - version skew detection.
//
// A browser tab can stay open for hours on a stale shell. The old shell
// references hashed chunks that a new release may have deleted, so the app
// polls /version.json (the mutable entrypoint, never cached) and offers a
// non-blocking refresh when the running build is no longer the current one.
//
// Rules (PLAYBOOK_DEVOPS_FRONTEND 5.2):
//   - poll on focus and on visibility change, not on a timer: a background
//     tab does not need to know.
//   - the prompt is non-blocking: the user keeps working, the refresh is
//     offered.
//   - a `minApi` below the running build forces a refresh: the backend
//     already answered "upgrade required".
//
// ponytail: the poll interval is a constant, not a config value; make it
// configurable when a host needs to tune it.

/** The shape of dist/version.json, written by scripts/seal-dist.sh. */
export interface VersionInfo {
  readonly version: string;
  readonly commit: string;
  readonly builtAt: string;
  readonly assetsManifest: string;
  readonly minApi?: string;
}

/** What the version watcher tells the shell to do. */
export type VersionAction =
  | { readonly kind: "none" }
  | { readonly kind: "offer-refresh"; readonly latest: string }
  | { readonly kind: "force-refresh"; readonly latest: string; readonly reason: string };

export interface VersionWatcherOptions {
  /** The version of the build that is currently running. */
  readonly currentVersion: string;
  /** Where /version.json lives. */
  readonly url?: string;
  /** Called when a newer build is available. */
  readonly onAction: (action: VersionAction) => void;
  /** Injected for tests; defaults to the global fetch. */
  readonly fetchImpl?: typeof fetch;
}

/**
 * Compare two semver-ish strings. Returns a positive number when `a` is
 * newer than `b`, negative when older, 0 when equal or incomparable.
 */
export function compareVersions(a: string, b: string): number {
  const parse = (value: string): number[] =>
    value
      .split(/[.+-]/)
      .map((part) => Number.parseInt(part, 10))
      .filter((n) => Number.isFinite(n));
  const left = parse(a);
  const right = parse(b);
  const length = Math.max(left.length, right.length);
  for (let i = 0; i < length; i += 1) {
    const l = left[i] ?? 0;
    const r = right[i] ?? 0;
    if (l !== r) return l - r;
  }
  return 0;
}

/**
 * Decide what to do given the running version and the fetched version
 * info. Pure: the network and the DOM live outside.
 */
export function decideAction(
  currentVersion: string,
  latest: VersionInfo | null,
  minApi?: string,
): VersionAction {
  if (!latest) return { kind: "none" };
  if (minApi !== undefined && compareVersions(currentVersion, minApi) < 0) {
    return { kind: "force-refresh", latest: latest.version, reason: `minApi ${minApi}` };
  }
  if (compareVersions(latest.version, currentVersion) > 0) {
    return { kind: "offer-refresh", latest: latest.version };
  }
  return { kind: "none" };
}

/**
 * Start watching for a newer release. Returns a stop function.
 */
export function startVersionWatcher(options: VersionWatcherOptions): () => void {
  const url = options.url ?? "/version.json";
  const fetchImpl = options.fetchImpl ?? fetch;

  let running = false;

  async function check(): Promise<void> {
    if (running) return;
    running = true;
    try {
      const response = await fetchImpl(url, { cache: "no-store", credentials: "omit" });
      if (!response.ok) return;
      const raw: unknown = await response.json();
      if (typeof raw !== "object" || raw === null) return;
      const info = raw as Partial<VersionInfo>;
      if (typeof info.version !== "string") return;
      const action = decideAction(
        options.currentVersion,
        {
          version: info.version,
          commit: typeof info.commit === "string" ? info.commit : "",
          builtAt: typeof info.builtAt === "string" ? info.builtAt : "",
          assetsManifest: typeof info.assetsManifest === "string" ? info.assetsManifest : "",
          ...(typeof info.minApi === "string" ? { minApi: info.minApi } : {}),
        },
        typeof info.minApi === "string" ? info.minApi : undefined,
      );
      if (action.kind !== "none") options.onAction(action);
    } catch {
      // A failed poll is not an error state: the app keeps running on the
      // build it already has.
    } finally {
      running = false;
    }
  }

  const onFocus = (): void => {
    void check();
  };
  const onVisibility = (): void => {
    if (document.visibilityState === "visible") void check();
  };

  window.addEventListener("focus", onFocus);
  document.addEventListener("visibilitychange", onVisibility);

  return () => {
    window.removeEventListener("focus", onFocus);
    document.removeEventListener("visibilitychange", onVisibility);
  };
}
