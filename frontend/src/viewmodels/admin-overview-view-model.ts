// <app> - ViewModel: the admin overview screen.
//
// A placeholder slice that demonstrates the loading -> ready transition and
// feeds a D3 chart. It holds no SDK dependency yet: there is no admin backend
// resource in this template. ponytail: replace the static metrics with
// sdk.admin.metrics() once the admin vertical slice lands.
import { type ChartDatum, type UiStatus } from "../core/types";

export interface AdminOverviewState {
  readonly status: UiStatus;
  readonly totalTenants: number;
  readonly totalUsers: number;
  readonly chartData: ChartDatum[];
}

export interface AdminOverviewViewModel {
  readonly getState: () => AdminOverviewState;
  readonly subscribe: (listener: () => void) => () => void;
  readonly load: () => Promise<void>;
}

const DEMO: AdminOverviewState = {
  status: "ready",
  totalTenants: 12,
  totalUsers: 342,
  chartData: [
    { label: "Starter", value: 6 },
    { label: "Growth", value: 4 },
    { label: "Enterprise", value: 2 },
  ],
};

export function createAdminOverviewViewModel(): AdminOverviewViewModel {
  let state: AdminOverviewState = { ...DEMO, status: "idle" };
  const listeners = new Set<() => void>();

  const set = (patch: Partial<AdminOverviewState>): void => {
    state = { ...state, ...patch };
    for (const listener of listeners) listener();
  };

  return {
    getState: () => state,

    subscribe: (listener) => {
      listeners.add(listener);
      return () => {
        listeners.delete(listener);
      };
    },

    load: () => {
      set({ status: "loading" });
      set({ ...DEMO, status: "ready" });
      return Promise.resolve();
    },
  };
}
