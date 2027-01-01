// <app> - login ViewModel tests. Hermetic: fake SDK + fake ports, no DOM.
import { describe, expect, it } from "vitest";
import { type Transport } from "../../../src/core/ports";
import { createSdk } from "../../../src/sdk";
import { createLoginViewModel } from "../../../src/viewmodels/login-view-model";

function makeViewModel(transport: Transport) {
  const navigated: string[] = [];
  return {
    viewModel: createLoginViewModel({
      sdk: createSdk({ baseUrl: "", transport, tokenStore: { getAccessToken: () => Promise.resolve(null) } }),
      navigator: { go: (route) => navigated.push(route) },
    }),
    navigated,
  };
}

describe("login view model", () => {
  it("starts idle with empty fields", () => {
    const { viewModel } = makeViewModel({ request: () => Promise.resolve({ status: 200, body: {} }) });
    expect(viewModel.getState().status).toBe("idle");
    expect(viewModel.getState().email).toBe("");
    expect(viewModel.getState().password).toBe("");
  });

  it("requires both fields before submitting", async () => {
    const { viewModel } = makeViewModel({ request: () => Promise.resolve({ status: 200, body: {} }) });
    await viewModel.submit();
    expect(viewModel.getState().errorKey).toBe("error.required");
    expect(viewModel.getState().status).toBe("idle");
  });

  it("navigates to the leads list on a successful login", async () => {
    const { viewModel, navigated } = makeViewModel({
      request: () => Promise.resolve({ status: 200, body: { accessToken: "token-1" } }),
    });
    viewModel.setEmail("ada@example.com");
    viewModel.setPassword("secret");
    await viewModel.submit();
    expect(navigated).toEqual(["/app/funnels/leads"]);
  });

  it("surfaces the unauthenticated error on a 401", async () => {
    const { viewModel } = makeViewModel({ request: () => Promise.resolve({ status: 401, body: null }) });
    viewModel.setEmail("ada@example.com");
    viewModel.setPassword("wrong");
    await viewModel.submit();
    expect(viewModel.getState().status).toBe("error");
    expect(viewModel.getState().errorKey).toBe("error.unauthenticated");
  });

  it("surfaces the network error on a transport failure", async () => {
    const transport: Transport = { request: () => Promise.reject(new Error("offline")) };
    const { viewModel } = makeViewModel(transport);
    viewModel.setEmail("ada@example.com");
    viewModel.setPassword("secret");
    await viewModel.submit();
    expect(viewModel.getState().errorKey).toBe("error.network");
  });
});
