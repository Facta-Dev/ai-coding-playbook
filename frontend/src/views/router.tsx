// <app> - a dependency-free router on history + popstate (no router library).
//
// The playbook recommends TanStack Router; this template ships the minimal
// equivalent so the gates stay library-light. navigate() pushes a history entry
// and emits a synthetic popstate so usePath() re-reads the location; Router is
// a render-prop that hands the current path to the composition root. See
// docs/adr/0003 for the upgrade path to TanStack Router.
import { useSyncExternalStore, type ReactNode } from "react";

function currentPath(): string {
  return window.location.pathname;
}

function subscribeToPath(onStoreChange: () => void): () => void {
  window.addEventListener("popstate", onStoreChange);
  return () => window.removeEventListener("popstate", onStoreChange);
}

/** Client-side navigation that keeps SPA state (no full reload). */
export function navigate(path: string): void {
  window.history.pushState(null, "", path);
  window.dispatchEvent(new PopStateEvent("popstate"));
}

/** The current pathname, re-read on every popstate. */
export function usePath(): string {
  return useSyncExternalStore(subscribeToPath, currentPath, currentPath);
}

export interface RouterProps {
  readonly children: (path: string) => ReactNode;
}

/** The composition root supplies a path -> view mapping. */
export function Router({ children }: RouterProps): ReactNode {
  return children(usePath());
}
