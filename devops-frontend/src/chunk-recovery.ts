// <app> - dynamic import failure recovery.
//
// A stale shell can reference a chunk that a new release deleted. The
// classic symptom is "Failed to fetch dynamically imported module". The
// fix is a single reload - but an unguarded reload loop turns a transient
// failure into an infinite refresh.
//
// Rules (PLAYBOOK_DEVOPS_FRONTEND 5.2):
//   - reload at most once, guarded by a session flag;
//   - report the failure to the RUM sink so the rate is visible;
//   - a second failure surfaces the error instead of looping.
//
// ponytail: the reload guard is a sessionStorage flag; swap it for a
// cookie or a server-provided hint if the host needs a longer memory.

/** Where the failure is reported. Injected so the test never hits a network. */
export type RumReporter = (event: { readonly name: string; readonly detail: string }) => void;

const GUARD_KEY = "<app>:chunk-recovery";

export interface ChunkRecoveryOptions {
  /** Called to reload the page. Defaults to `location.reload()`. */
  readonly reload?: () => void;
  /** Called to report the failure. Optional. */
  readonly report?: RumReporter;
  /** Storage used for the reload guard. Defaults to sessionStorage. */
  readonly storage?: Pick<Storage, "getItem" | "setItem" | "removeItem">;
}

/**
 * Run a dynamic import with one-shot recovery. On a failure the page is
 * reloaded once; on a second failure the error is rethrown.
 */
export async function withChunkRecovery<T>(
  load: () => Promise<T>,
  options: ChunkRecoveryOptions = {},
): Promise<T> {
  const storage =
    options.storage ?? (typeof sessionStorage === "undefined" ? undefined : sessionStorage);
  const reload = options.reload ?? ((): void => location.reload());
  const report = options.report;

  try {
    return await load();
  } catch (cause) {
    const detail = String(cause);

    const alreadyReloaded = storage?.getItem(GUARD_KEY) === "1";
    if (alreadyReloaded) {
      report?.({ name: "chunk_load_failed", detail });
      throw cause;
    }

    storage?.setItem(GUARD_KEY, "1");
    report?.({ name: "chunk_load_recovered", detail });
    reload();
    // The reload is asynchronous in practice; the promise never settles
    // because the document is replaced. Awaiting a never-resolving
    // promise keeps the caller from continuing with a half-loaded module.
    return await new Promise<T>(() => {});
  }
}

/**
 * Clear the reload guard. Call it once the app has booted successfully so
 * the next failure is allowed to reload again.
 */
export function clearChunkRecoveryGuard(
  storage:
    Pick<Storage, "getItem" | "setItem" | "removeItem"> | undefined = typeof sessionStorage ===
  "undefined"
    ? undefined
    : sessionStorage,
): void {
  storage?.removeItem(GUARD_KEY);
}
