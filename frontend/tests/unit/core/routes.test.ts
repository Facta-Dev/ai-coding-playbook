// <app> - route builder tests. Paths are built in exactly one place (core),
// mirroring the frontend half of PLAYBOOK_URLS.md and the four experience
// domains (landings, auth, user, admin).
import { describe, expect, it } from "vitest";
import { routes } from "../../../src/core/routes";

describe("routes", () => {
  it("builds the home landing path", () => {
    expect(routes.landing.home()).toBe("/");
  });

  it("builds the login path", () => {
    expect(routes.auth.login()).toBe("/auth/login");
  });

  it("builds the leads list path", () => {
    expect(routes.user.leads()).toBe("/app/funnels/leads");
  });

  it("builds the lead detail path", () => {
    expect(routes.user.lead("lead-1")).toBe("/app/funnels/leads/lead-1");
  });

  it("builds the admin overview path", () => {
    expect(routes.admin.overview()).toBe("/admin");
  });
});
