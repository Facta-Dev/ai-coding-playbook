// <app> - the leads list View (PLAYBOOK_FRONTEND §7.1).
//
// Renders the paginated table, the D3 funnel chart and the stage-change modal,
// all driven by the ViewModel. The View holds no business logic: it forwards
// events and maps the state union to markup. Loading, empty and error each get
// their own surface (skeleton / empty / alert-with-retry); a page change keeps
// the stale table visible with a disabled pagination bar rather than flashing
// empty.

import { useEffect } from "react";
import { STAGES, type Stage } from "../../core/types";
import { type LeadsListViewModel } from "../../viewmodels/leads-list-view-model";
import { usePageTranslation } from "../i18n/usePageTranslation";
import { AnimatedModal } from "../ui/AnimatedModal";
import { Empty } from "../ui/Empty";
import { ErrorState } from "../ui/ErrorState";
import { FunnelConversionD3Chart } from "../ui/charts/FunnelConversionD3Chart";
import { PaginationBar } from "../ui/PaginationBar";
import { TableSkeleton } from "../ui/Skeleton";
import { useUrlPagination } from "../ui/useUrlPagination";
import { useViewModel } from "../useViewModel";

export interface LeadsListViewProps {
  readonly viewModel: LeadsListViewModel;
}

export function LeadsListView({ viewModel }: LeadsListViewProps) {
  const state = useViewModel(viewModel);
  const { t } = usePageTranslation("leads-list");

  useUrlPagination(
    state.pagination.page,
    state.pagination.pageSize,
    (page) => void viewModel.setPage(page),
    (pageSize) => void viewModel.setPageSize(pageSize),
  );

  useEffect(() => {
    void viewModel.load();
  }, [viewModel]);

  const isLoading = state.status === "loading";

  // Initial load (no stale items yet): show a skeleton sized to the page.
  if (state.status === "idle" || (isLoading && state.items.length === 0)) {
    return (
      <main className="leads">
        <h1>{t("pageTitle")}</h1>
        <TableSkeleton rows={state.pagination.pageSize} columns={4} />
      </main>
    );
  }

  if (state.status === "empty") {
    return (
      <main className="leads">
        <h1>{t("pageTitle")}</h1>
        <Empty title={t("empty")} />
      </main>
    );
  }

  if (state.status !== "ready" && state.status !== "loading") {
    return (
      <main className="leads">
        <h1>{t("pageTitle")}</h1>
        <ErrorState title={t(state.errorKey ?? "error.server")} onRetry={() => void viewModel.load()} />
      </main>
    );
  }

  const stageLabel = (stage: Stage): string => t(`stage.${stage}`);
  const activeLead = state.activeLead;

  return (
    <main className="leads">
      <h1>{t("pageTitle")}</h1>
      <p>{t("pageSubtitle")}</p>

      <FunnelConversionD3Chart data={state.chartData} ariaLabel={t("chart.ariaLabel")} />

      <table>
        <thead>
          <tr>
            <th>{t("table.name")}</th>
            <th>{t("table.email")}</th>
            <th>{t("table.stage")}</th>
            <th>{t("table.actions")}</th>
          </tr>
        </thead>
        <tbody>
          {state.items.map((lead) => (
            <tr key={lead.id}>
              <td>{lead.name}</td>
              <td>{lead.email}</td>
              <td>{stageLabel(lead.stage)}</td>
              <td>
                <button type="button" onClick={() => viewModel.openLeadModal(lead.id)}>
                  {t("actions.open")}
                </button>
              </td>
            </tr>
          ))}
        </tbody>
      </table>

      <PaginationBar
        page={state.pagination.page}
        pageSize={state.pagination.pageSize}
        totalItems={state.pagination.totalItems ?? 0}
        hasNext={state.pagination.hasMore}
        isLoading={isLoading}
        onPage={(page) => void viewModel.setPage(page)}
        onPageSize={(pageSize) => void viewModel.setPageSize(pageSize)}
      />

      <AnimatedModal
        open={activeLead !== null}
        onClose={() => viewModel.closeLeadModal()}
        titleId="lead-stage-modal-title"
        title={t("modal.title")}
      >
        {activeLead !== null ? (
          <div className="stage-picker" role="group" aria-label={t("modal.title")}>
            {STAGES.map((stage) => (
              <button
                key={stage}
                type="button"
                disabled={state.isSaving || stage === activeLead.stage}
                onClick={() => void viewModel.confirmStageChange(activeLead.id, stage)}
              >
                {stageLabel(stage)}
              </button>
            ))}
          </div>
        ) : null}
      </AnimatedModal>
    </main>
  );
}
