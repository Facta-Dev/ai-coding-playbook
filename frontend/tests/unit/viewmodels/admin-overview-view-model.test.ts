// <app> - admin overview ViewModel tests. The placeholder slice transitions
// idle -> loading -> ready and exposes the demo metrics + chart data.
import { describe, expect, it } from "vitest";
import { createAdminOverviewViewModel } from "../../../src/viewmodels/admin-overview-view-model";

describe("admin overview view model", () => {
  it("starts idle", () => {
    const viewModel = createAdminOverviewViewModel();
    expect(viewModel.getState().status).toBe("idle");
  });

  it("goes ready with metrics and chart data after load", async () => {
    const viewModel = createAdminOverviewViewModel();
    await viewModel.load();
    const state = viewModel.getState();
    expect(state.status).toBe("ready");
    expect(state.totalTenants).toBeGreaterThan(0);
    expect(state.totalUsers).toBeGreaterThan(0);
    expect(state.chartData.length).toBeGreaterThan(0);
  });

  it("notifies subscribers on load", async () => {
    const viewModel = createAdminOverviewViewModel();
    let calls = 0;
    viewModel.subscribe(() => {
      calls += 1;
    });
    await viewModel.load();
    expect(calls).toBe(2); // loading, then ready
  });
});
