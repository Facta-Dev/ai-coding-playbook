// <app> - the composition root. The one place that wires the layers: it picks
// the transport (a demo in-memory adapter here, swap for fetchTransport against
// a real backend), builds the SDK and the ViewModels, and maps the router path
// to the four experience domains (landings, auth, user, admin).
import { hasMorePages, paginate } from "./core/pagination";
import { type Transport, type TransportResponse } from "./core/ports";
import { routes } from "./core/routes";
import { asLeadId, type LeadSummary } from "./core/types";
import { createSdk } from "./sdk";
import { createAdminOverviewViewModel } from "./viewmodels/admin-overview-view-model";
import { createLeadsListViewModel } from "./viewmodels/leads-list-view-model";
import { createLoginViewModel } from "./viewmodels/login-view-model";
import { AdminOverviewView } from "./views/admin/AdminOverviewView";
import { LoginView } from "./views/auth/LoginView";
import { HomeLandingPage } from "./views/landings/HomeLandingPage";
import { Router, navigate } from "./views/router";
import { LeadsListView } from "./views/user/LeadsListView";

// Demo fixture data so the template renders without a backend. Replace with the
// real resource responses once the API exists (ponytail: in-memory, swappable).
const DEMO_LEADS: readonly LeadSummary[] = [
  { id: asLeadId("lead-1"), name: "Ada Lovelace", email: "ada@example.com", stage: "new" },
  { id: asLeadId("lead-2"), name: "Alan Turing", email: "alan@example.com", stage: "contacted" },
  { id: asLeadId("lead-3"), name: "Grace Hopper", email: "grace@example.com", stage: "qualified" },
  { id: asLeadId("lead-4"), name: "Katherine Johnson", email: "katherine@example.com", stage: "qualified" },
  { id: asLeadId("lead-5"), name: "Margaret Hamilton", email: "margaret@example.com", stage: "won" },
  { id: asLeadId("lead-6"), name: "Barbara Liskov", email: "barbara@example.com", stage: "won" },
  { id: asLeadId("lead-7"), name: "Annie Easley", email: "annie@example.com", stage: "lost" },
  { id: asLeadId("lead-8"), name: "Mary Jackson", email: "mary@example.com", stage: "new" },
  { id: asLeadId("lead-9"), name: "Dorothy Vaughan", email: "dorothy@example.com", stage: "contacted" },
  { id: asLeadId("lead-10"), name: "Radia Perlman", email: "radia@example.com", stage: "qualified" },
  { id: asLeadId("lead-11"), name: "Frances Allen", email: "frances@example.com", stage: "won" },
  { id: asLeadId("lead-12"), name: "Shafi Goldwasser", email: "shafi@example.com", stage: "new" },
];

const demoTransport: Transport = {
  request(path: string, init?: { method?: string }): Promise<TransportResponse> {
    const method = init?.method ?? "GET";
    if (path.startsWith("/api/v1/app/funnels/leads") && method === "GET") {
      const url = new URL(path, "http://demo.local");
      const page = Number(url.searchParams.get("page") ?? "1");
      const pageSize = Number(url.searchParams.get("pageSize") ?? "10");
      const items = paginate(DEMO_LEADS, page, pageSize);
      return Promise.resolve({
        status: 200,
        body: {
          items,
          page,
          pageSize,
          totalItems: DEMO_LEADS.length,
          nextCursor: null,
          hasMore: hasMorePages(page, pageSize, DEMO_LEADS.length),
        },
      });
    }
    if (path === "/api/v1/auth/login" && method === "POST") {
      return Promise.resolve({ status: 200, body: { accessToken: "demo-token" } });
    }
    return Promise.resolve({ status: 404, body: null });
  },
};

const sdk = createSdk({
  baseUrl: "",
  transport: demoTransport,
  tokenStore: { getAccessToken: () => Promise.resolve(null) },
});

const navigator = {
  go: (route: string): void => navigate(route),
};

const notifier = {
  success: (): void => {},
  error: (): void => {},
};

const leadsListViewModel = createLeadsListViewModel({ sdk, notifier });
const loginViewModel = createLoginViewModel({ sdk, navigator });
const adminViewModel = createAdminOverviewViewModel();

export function App() {
  return (
    <Router>
      {(path) => {
        if (path === routes.landing.home()) return <HomeLandingPage />;
        if (path === routes.auth.login()) return <LoginView viewModel={loginViewModel} />;
        if (path === routes.user.leads()) return <LeadsListView viewModel={leadsListViewModel} />;
        if (path === routes.admin.overview()) return <AdminOverviewView viewModel={adminViewModel} />;
        return <HomeLandingPage />;
      }}
    </Router>
  );
}
