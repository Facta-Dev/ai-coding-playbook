// <app> - the admin overview View.
//
// Renders the platform metrics and a D3 chart. The ViewModel is a placeholder
// that will consume sdk.admin.metrics() once the admin backend slice lands.
import { useEffect } from "react";
import { type AdminOverviewViewModel } from "../../viewmodels/admin-overview-view-model";
import { usePageTranslation } from "../i18n/usePageTranslation";
import { FunnelConversionD3Chart } from "../ui/charts/FunnelConversionD3Chart";
import { useViewModel } from "../useViewModel";

export interface AdminOverviewViewProps {
  readonly viewModel: AdminOverviewViewModel;
}

export function AdminOverviewView({ viewModel }: AdminOverviewViewProps) {
  const state = useViewModel(viewModel);
  const { t } = usePageTranslation("admin-overview");

  useEffect(() => {
    void viewModel.load();
  }, [viewModel]);

  if (state.status === "loading" || state.status === "idle") {
    return <p role="status">{t("loading")}</p>;
  }

  return (
    <main className="admin">
      <h1>{t("pageTitle")}</h1>
      <p>{t("pageSubtitle")}</p>

      <dl>
        <dt>{t("metric.tenants")}</dt>
        <dd>{state.totalTenants}</dd>
        <dt>{t("metric.users")}</dt>
        <dd>{state.totalUsers}</dd>
      </dl>

      <FunnelConversionD3Chart data={state.chartData} ariaLabel={t("chart.ariaLabel")} />
    </main>
  );
}
