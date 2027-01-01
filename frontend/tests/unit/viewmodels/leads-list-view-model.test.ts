// <app> - leads list ViewModel tests. Hermetic: driven against a fake SDK
// (the real createSdk + a fake transport), no DOM and no network.
import { describe, expect, it } from "vitest";
import { type Transport } from "../../../src/core/ports";
import { asLeadId, type LeadSummary, type Stage } from "../../../src/core/types";
import { createSdk, type AppSdk } from "../../../src/sdk";
import { createLeadsListViewModel } from "../../../src/viewmodels/leads-list-view-model";

function makeLead(id: string, stage: Stage, name = id): LeadSummary {
  return { id: asLeadId(id), name, email: `${id}@example.com`, stage };
}

function listTransport(items: LeadSummary[]): Transport {
  return {
    request: () =>
      Promise.resolve({
        status: 200,
        body: { items, page: 1, pageSize: 10, totalItems: items.length, nextCursor: null, hasMore: false },
      }),
  };
}

function errorTransport(status: number): Transport {
  return { request: () => Promise.resolve({ status, body: null }) };
}

function sdkWith(transport: Transport): AppSdk {
  return createSdk({ baseUrl: "", transport, tokenStore: { getAccessToken: () => Promise.resolve(null) } });
}

function makeViewModel(transport: Transport) {
  const notifications: string[] = [];
  return {
    viewModel: createLeadsListViewModel({
      sdk: sdkWith(transport),
      notifier: {
        success: (key) => notifications.push(key),
        error: (key) => notifications.push(key),
      },
    }),
    notifications,
  };
}

const THREE_LEADS = [
  makeLead("lead-1", "new"),
  makeLead("lead-2", "qualified"),
  makeLead("lead-3", "qualified"),
];

describe("leads list view model", () => {
  it("starts idle with no items", () => {
    const { viewModel } = makeViewModel(listTransport(THREE_LEADS));
    expect(viewModel.getState().status).toBe("idle");
    expect(viewModel.getState().items).toEqual([]);
  });

  it("goes ready with items after load", async () => {
    const { viewModel } = makeViewModel(listTransport(THREE_LEADS));
    await viewModel.load();
    expect(viewModel.getState().status).toBe("ready");
    expect(viewModel.getState().items).toHaveLength(3);
  });

  it("derives the funnel chart data from the loaded items", async () => {
    const { viewModel } = makeViewModel(listTransport(THREE_LEADS));
    await viewModel.load();
    const byStage = Object.fromEntries(viewModel.getState().chartData.map((d) => [d.label, d.value]));
    expect(byStage["new"]).toBe(1);
    expect(byStage["qualified"]).toBe(2);
  });

  it("goes empty when the SDK returns no items", async () => {
    const { viewModel } = makeViewModel(listTransport([]));
    await viewModel.load();
    expect(viewModel.getState().status).toBe("empty");
  });

  it("goes offline on a network failure", async () => {
    const transport: Transport = { request: () => Promise.reject(new Error("offline")) };
    const { viewModel } = makeViewModel(transport);
    await viewModel.load();
    expect(viewModel.getState().status).toBe("offline");
    expect(viewModel.getState().errorKey).toBe("error.network");
  });

  it("goes forbidden on a 403", async () => {
    const { viewModel } = makeViewModel(errorTransport(403));
    await viewModel.load();
    expect(viewModel.getState().status).toBe("forbidden");
  });

  it("opens and closes the stage modal", async () => {
    const { viewModel } = makeViewModel(listTransport(THREE_LEADS));
    await viewModel.load();
    viewModel.openLeadModal(asLeadId("lead-1"));
    expect(viewModel.getState().activeLead?.id).toBe(asLeadId("lead-1"));
    viewModel.closeLeadModal();
    expect(viewModel.getState().activeLead).toBeNull();
  });

  it("confirms a stage change, updates the item and closes the modal", async () => {
    const transport: Transport = {
      request: (_path, init) => {
        if (init?.method === "PATCH" && typeof init.body === "object" && init.body !== null && "stage" in init.body) {
          const stage = (init.body as { stage: Stage }).stage;
          // The update endpoint returns a full Lead; the SDK validates the shape.
          return Promise.resolve({
            status: 200,
            body: {
              id: asLeadId("lead-1"),
              name: "lead-1",
              email: "lead-1@example.com",
              stage,
              campaignId: "campaign-1",
              createdAt: "2026-01-01T00:00:00.000Z",
            },
          });
        }
        return Promise.resolve({
          status: 200,
          body: { items: THREE_LEADS, page: 1, pageSize: 10, totalItems: 3, nextCursor: null, hasMore: false },
        });
      },
    };
    const { viewModel, notifications } = makeViewModel(transport);
    await viewModel.load();
    viewModel.openLeadModal(asLeadId("lead-1"));
    await viewModel.confirmStageChange(asLeadId("lead-1"), "qualified");
    expect(viewModel.getState().activeLead).toBeNull();
    expect(viewModel.getState().items.find((i) => i.id === asLeadId("lead-1"))?.stage).toBe("qualified");
    expect(notifications).toEqual(["leads.stageChanged"]);
  });

  it("notifies subscribers on each state change", async () => {
    const { viewModel } = makeViewModel(listTransport(THREE_LEADS));
    let calls = 0;
    viewModel.subscribe(() => {
      calls += 1;
    });
    await viewModel.load();
    expect(calls).toBe(2); // loading, then ready
  });
});
