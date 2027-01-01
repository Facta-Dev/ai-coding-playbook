---
paths:
  - "src/core/routes.ts"
  - "src/views/router.tsx"
---

# URL and route rules

Binding (read before editing here): `PLAYBOOK_URLS.md` and
`src/core/routes.ts`.

- `src/core/routes.ts` is the single source of route paths: every path is built
  there (`routes.auth.login()`, `routes.user.lead(id)`), never hard-coded in a
  component. The frontend half of `PLAYBOOK_URLS.md` mirrors
  `/{userType}/{module}/{resource}[/{resourceId}]`.
- `src/views/router.tsx` is a dependency-free router (history + `popstate`);
  `navigate()` is the only way a path changes. No router library without a
  playbook change.
- The `{userType}` segment is an experience namespace, never an authorization
  claim: permissions are validated server-side by session and RBAC. The UI may
  hide an action with `can()`, but never decides access.
- A new route adds its builder in `src/core/routes.ts` and its View wiring in
  the composition root in the same change. Pagination and filters sync to the
  URL via `useUrlPagination`, not `window.location`.
- A route shape change updates the builder, its test
  (`tests/unit/core/routes.test.ts`) and every caller in one change.
