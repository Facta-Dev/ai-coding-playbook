// <app> - leads list View render-output tests. Rendered to a string with
// react-dom/server in node, so the D3 drawing effect and the Motion animation
// lifecycle do not run (no DOM); the test asserts the accessible shell the
// chart and modal render.
import { createElement } from "react";
import { renderToString } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { type Transport } from "../../../src/core/ports";
import { asLeadId, type LeadSummary } from "../../../src/core/types";
import { createSdk } from "../../../src/sdk";
import { createLeadsListViewModel, type LeadsListViewModel } from "../../../src/viewmodels/leads-list-view-model";
import { LeadsListView } from "../../../src/views/user/LeadsListView";

function makeLead(id: string): LeadSummary {
  return { id: asLeadId(id), name: `Lead ${id}`, email: `${id}@example.com`, stage: "new" };
}

const LEADS = [makeLead("lead-1"), makeLead("lead-2")];

function makeViewModel(transport: Transport): LeadsListViewModel {
  return createLeadsListViewModel({
    sdk: createSdk({ baseUrl: "", transport, tokenStore: { getAccessToken: () => Promise.resolve(null) } }),
    notifier: { success: () => {}, error: () => {} },
  });
}

function listTransport(): Transport {
  return {
    request: () =>
      Promise.resolve({
        status: 200,
        body: { items: LEADS, page: 1, pageSize: 10, totalItems: LEADS.length, nextCursor: null, hasMore: false },
      }),
  };
}

function render(viewModel: LeadsListViewModel): string {
  return renderToString(createElement(LeadsListView, { viewModel }));
}

describe("leads list view", () => {
  it("renders the D3 chart with an accessible label", async () => {
    const viewModel = makeViewModel(listTransport());
    await viewModel.load();
    const html = render(viewModel);
    expect(html).toContain('role="img"');
    expect(html).toContain("Bar chart of leads by stage");
  });

  it("renders the lead rows", async () => {
    const viewModel = makeViewModel(listTransport());
    await viewModel.load();
    const html = render(viewModel);
    expect(html).toContain("Lead lead-1");
    expect(html).toContain("lead-1@example.com");
  });

  it("renders the pagination bar", async () => {
    const viewModel = makeViewModel(listTransport());
    await viewModel.load();
    const html = render(viewModel);
    expect(html).toContain("pagination-bar");
  });

  it("renders the modal when a lead is open", async () => {
    const viewModel = makeViewModel(listTransport());
    await viewModel.load();
    viewModel.openLeadModal(asLeadId("lead-1"));
    const html = render(viewModel);
    expect(html).toContain('role="dialog"');
    expect(html).toContain("Change stage");
  });

  it("renders a skeleton on the initial idle state", () => {
    const viewModel = makeViewModel(listTransport());
    const html = render(viewModel);
    expect(html).toContain("table-skeleton");
    expect(html).toContain('aria-hidden="true"');
  });

  it("renders the empty state when there are no leads", async () => {
    const emptyTransport: Transport = {
      request: () =>
        Promise.resolve({
          status: 200,
          body: { items: [], page: 1, pageSize: 10, totalItems: 0, nextCursor: null, hasMore: false },
        }),
    };
    const viewModel = makeViewModel(emptyTransport);
    await viewModel.load();
    const html = render(viewModel);
    expect(html).toContain("empty-state");
    expect(html).toContain("No leads yet.");
  });

  it("renders an alert with a retry on a failure", async () => {
    const errorTransport: Transport = {
      request: () => Promise.resolve({ status: 403, body: { requiredPermission: "funnels.leads.read" } }),
    };
    const viewModel = makeViewModel(errorTransport);
    await viewModel.load();
    const html = render(viewModel);
    expect(html).toContain('role="alert"');
    expect(html).toContain("Try again");
  });
});
