// <app> - ViewModel: the login screen (PLAYBOOK_FRONTEND §4.1).
//
// Form state, client-side validation and the submit command with no React. On
// success it navigates to the user experience via the Navigator port; the
// backend is still the authority for credentials (the SDK maps 401/403).
import { type Navigator } from "../core/ports";
import { routes } from "../core/routes";
import { type AppSdk } from "../sdk";
import { messageKeyFromSdkError } from "./errors";

export type LoginStatus = "idle" | "submitting" | "error";

export interface LoginState {
  readonly status: LoginStatus;
  readonly email: string;
  readonly password: string;
  readonly errorKey: string | null;
}

export interface LoginViewModel {
  readonly getState: () => LoginState;
  readonly subscribe: (listener: () => void) => () => void;
  readonly setEmail: (email: string) => void;
  readonly setPassword: (password: string) => void;
  readonly submit: () => Promise<void>;
}

export interface LoginDeps {
  readonly sdk: AppSdk;
  readonly navigator: Navigator;
}

const INITIAL: LoginState = { status: "idle", email: "", password: "", errorKey: null };

export function createLoginViewModel(deps: LoginDeps): LoginViewModel {
  const { sdk, navigator } = deps;
  let state: LoginState = INITIAL;
  const listeners = new Set<() => void>();

  const set = (patch: Partial<LoginState>): void => {
    state = { ...state, ...patch };
    for (const listener of listeners) listener();
  };

  return {
    getState: () => state,

    subscribe: (listener) => {
      listeners.add(listener);
      return () => {
        listeners.delete(listener);
      };
    },

    setEmail: (email) => set({ email, errorKey: null }),

    setPassword: (password) => set({ password, errorKey: null }),

    submit: async () => {
      if (state.status === "submitting") return;
      if (state.email.trim() === "" || state.password === "") {
        set({ errorKey: "error.required" });
        return;
      }
      set({ status: "submitting", errorKey: null });
      const result = await sdk.auth.login({ email: state.email, password: state.password });
      if (!result.ok) {
        set({ status: "error", errorKey: messageKeyFromSdkError(result.error) });
        return;
      }
      set({ status: "idle" });
      navigator.go(routes.user.leads());
    },
  };
}
