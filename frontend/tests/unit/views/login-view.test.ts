// <app> - login View render-output tests. Rendered to a string with
// react-dom/server in node (no DOM), so the submit lifecycle does not run; the
// test asserts the accessible shell: the error element is linked to the fields
// via aria-describedby, and the forgot-password + terms links render.
import { createElement } from "react";
import { renderToString } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { createSdk } from "../../../src/sdk";
import { createLoginViewModel, type LoginViewModel } from "../../../src/viewmodels/login-view-model";
import { LoginView } from "../../../src/views/auth/LoginView";

function makeViewModel(): LoginViewModel {
  return createLoginViewModel({
    sdk: createSdk({
      baseUrl: "",
      transport: { request: () => Promise.resolve({ status: 200, body: {} }) },
      tokenStore: { getAccessToken: () => Promise.resolve(null) },
    }),
    navigator: { go: () => {} },
  });
}

describe("login view", () => {
  it("links the error message to the fields via aria-describedby", async () => {
    const viewModel = makeViewModel();
    await viewModel.submit(); // empty fields -> error.required
    const html = renderToString(createElement(LoginView, { viewModel }));
    expect(html).toContain('id="login-error"');
    expect(html).toContain('aria-describedby="login-error"');
    expect(html).toContain("Email and password are required.");
  });

  it("renders the forgot-password link and the terms line", () => {
    const html = renderToString(createElement(LoginView, { viewModel: makeViewModel() }));
    expect(html).toContain("Forgot password?");
    expect(html).toContain("Terms");
    expect(html).toContain("Privacy Policy");
  });
});
