// <app> - core: route builders (PLAYBOOK_FRONTEND §5.1).
//
// A path is built in exactly one place. Views and ViewModels never concatenate
// URLs by hand; they call these builders, which mirror the frontend half of
// PLAYBOOK_URLS.md and the four experience domains (landings, auth, user,
// admin).

export const routes = {
  landing: {
    /** The public home landing: / */
    home: (): string => "/",
  },
  auth: {
    /** The sign-in screen: /auth/login */
    login: (): string => "/auth/login",
  },
  user: {
    /** The paginated leads list: /app/funnels/leads */
    leads: (): string => "/app/funnels/leads",
    /** The lead detail screen: /app/funnels/leads/:leadId */
    lead: (leadId: string): string => `/app/funnels/leads/${leadId}`,
  },
  admin: {
    /** The admin overview console: /admin */
    overview: (): string => "/admin",
  },
};
