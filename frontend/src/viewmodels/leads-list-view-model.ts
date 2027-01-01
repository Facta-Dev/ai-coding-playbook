// <app> - ViewModel: the leads list screen (PLAYBOOK_FRONTEND §7.1).
//
// Presentation state and commands with no React, no DOM and no JSX. It loads a
// page of leads through the SDK, derives the funnel chart data, and owns the
// stage-change modal flow. The React binding lives in src/views/useViewModel.ts.
import { type Notifier } from "../core/ports";
import { STAGES, type ChartDatum, type LeadId, type LeadSummary, type Stage, type UiStatus } from "../core/types";
import { type AppSdk } from "../sdk";
import { messageKeyFromSdkError, statusFromSdkError } from "./errors";

export interface LeadsListState {
  readonly status: UiStatus;
  readonly items: LeadSummary[];
  readonly pagination: { readonly page: number; readonly pageSize: number; readonly totalItems: number | null; readonly hasMore: boolean };
  readonly chartData: ChartDatum[];
  readonly activeLead: LeadSummary | null;
  readonly isSaving: boolean;
  readonly errorKey: string | null;
}

export interface LeadsListViewModel {
  readonly getState: () => LeadsListState;
  readonly subscribe: (listener: () => void) => () => void;
  readonly load: (params?: { page?: number; pageSize?: number }) => Promise<void>;
  readonly setPage: (page: number) => Promise<void>;
  readonly setPageSize: (pageSize: number) => Promise<void>;
  readonly openLeadModal: (leadId: LeadId) => void;
  readonly closeLeadModal: () => void;
  readonly confirmStageChange: (leadId: LeadId, stage: Stage) => Promise<void>;
}

export interface LeadsListDeps {
  readonly sdk: AppSdk;
  readonly notifier: Notifier;
}

/** Counts leads per stage so the D3 funnel chart has one datum per stage. */
function funnelFrom(items: readonly LeadSummary[]): ChartDatum[] {
  const counts = new Map<Stage, number>();
  for (const item of items) counts.set(item.stage, (counts.get(item.stage) ?? 0) + 1);
  return STAGES.map((stage) => ({ label: stage, value: counts.get(stage) ?? 0 }));
}

const INITIAL: LeadsListState = {
  status: "idle",
  items: [],
  pagination: { page: 1, pageSize: 10, totalItems: null, hasMore: false },
  chartData: [],
  activeLead: null,
  isSaving: false,
  errorKey: null,
};

export function createLeadsListViewModel(deps: LeadsListDeps): LeadsListViewModel {
  const { sdk, notifier } = deps;
  let state: LeadsListState = INITIAL;
  const listeners = new Set<() => void>();

  const set = (patch: Partial<LeadsListState>): void => {
    state = { ...state, ...patch };
    for (const listener of listeners) listener();
  };

  const load = async (params: { page?: number; pageSize?: number } = {}): Promise<void> => {
    const page = params.page ?? state.pagination.page;
    const pageSize = params.pageSize ?? state.pagination.pageSize;
    set({ status: "loading", errorKey: null });
    const result = await sdk.app.funnels.leads.list({ page, pageSize });
    if (!result.ok) {
      set({ status: statusFromSdkError(result.error), errorKey: messageKeyFromSdkError(result.error), items: [] });
      return;
    }
    const value = result.value;
    set({
      status: value.items.length === 0 ? "empty" : "ready",
      items: value.items,
      pagination: {
        page: value.page,
        pageSize: value.pageSize,
        totalItems: value.totalItems,
        hasMore: value.hasMore,
      },
      chartData: funnelFrom(value.items),
    });
  };

  const setPage = (page: number): Promise<void> => load({ page });
  const setPageSize = (pageSize: number): Promise<void> => load({ page: 1, pageSize });

  const openLeadModal = (leadId: LeadId): void => {
    const lead = state.items.find((item) => item.id === leadId) ?? null;
    if (lead !== null) set({ activeLead: lead });
  };

  const closeLeadModal = (): void => set({ activeLead: null });

  const confirmStageChange = async (leadId: LeadId, stage: Stage): Promise<void> => {
    if (state.isSaving) return;
    set({ isSaving: true, errorKey: null });
    const result = await sdk.app.funnels.leads.update(leadId, { stage });
    if (!result.ok) {
      set({ isSaving: false, errorKey: messageKeyFromSdkError(result.error) });
      return;
    }
    const nextItems = state.items.map((item) => (item.id === leadId ? { ...item, stage } : item));
    set({
      isSaving: false,
      items: nextItems,
      chartData: funnelFrom(nextItems),
      activeLead: null,
    });
    notifier.success("leads.stageChanged");
  };

  return {
    getState: () => state,
    subscribe: (listener) => {
      listeners.add(listener);
      return () => {
        listeners.delete(listener);
      };
    },
    load,
    setPage,
    setPageSize,
    openLeadModal,
    closeLeadModal,
    confirmStageChange,
  };
}
