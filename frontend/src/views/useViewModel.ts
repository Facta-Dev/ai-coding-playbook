// <app> - the one React binding for a ViewModel store.
//
// A ViewModel exposes getState/subscribe; this hook subscribes via
// useSyncExternalStore so a View re-renders on every state change. It replaces
// per-feature hook bindings with a single generic one.
import { useSyncExternalStore } from "react";

export interface ViewModelStore<T> {
  readonly getState: () => T;
  readonly subscribe: (listener: () => void) => () => void;
}

export function useViewModel<T>(store: ViewModelStore<T>): T {
  return useSyncExternalStore(store.subscribe, store.getState, store.getState);
}
