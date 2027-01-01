// <app> - the login View (PLAYBOOK_FRONTEND §4.2).
//
// Renders the form state and forwards events to the ViewModel; the ViewModel
// owns validation and the SDK call. No fetch, no SDK import here. The error is
// linked to the fields with aria-describedby, the submit button swaps copy and
// disables while submitting, and a "forgot password" + terms line sit under the
// form. The right panel is a decorative, aria-hidden visual.
import { type LoginViewModel } from "../../viewmodels/login-view-model";
import { usePageTranslation } from "../i18n/usePageTranslation";
import { BrandIsotype } from "../ui/BrandIsotype";
import { useViewModel } from "../useViewModel";

export interface LoginViewProps {
  readonly viewModel: LoginViewModel;
}

export function LoginView({ viewModel }: LoginViewProps) {
  const state = useViewModel(viewModel);
  const { t } = usePageTranslation("login");

  return (
    <main className="auth">
      <div className="auth-grid">
        <div className="auth-panel">
          <BrandIsotype alt={t("brand.isotypeAlt")} variant="mark" size="md" />
          <span className="eyebrow">{t("eyebrow")}</span>
          <h1>{t("pageTitle")}</h1>
          <p className="auth-subtitle">{t("subtitle")}</p>

          <form
            onSubmit={(event) => {
              event.preventDefault();
              void viewModel.submit();
            }}
          >
            <label htmlFor="login-email">
              {t("email.label")}
              <input
                id="login-email"
                type="email"
                value={state.email}
                autoComplete="email"
                aria-describedby={state.errorKey !== null ? "login-error" : undefined}
                onChange={(event) => viewModel.setEmail(event.target.value)}
              />
            </label>

            <label htmlFor="login-password">
              {t("password.label")}
              <input
                id="login-password"
                type="password"
                value={state.password}
                autoComplete="current-password"
                aria-describedby={state.errorKey !== null ? "login-error" : undefined}
                onChange={(event) => viewModel.setPassword(event.target.value)}
              />
            </label>

            {state.errorKey !== null ? (
              <p id="login-error" className="auth-error" role="alert">
                {t(state.errorKey)}
              </p>
            ) : null}

            <button type="submit" disabled={state.status === "submitting"}>
              {state.status === "submitting" ? t("submitting") : t("submit")}
            </button>
          </form>

          <a className="auth-link" href="#forgot-password">
            {t("forgotPassword")}
          </a>

          <p className="auth-terms">
            {t("terms.prefix")} <a href="#terms">{t("terms.terms")}</a> {t("terms.and")}{" "}
            <a href="#privacy">{t("terms.privacy")}</a>
          </p>
        </div>

        <div className="auth-visual" aria-hidden="true" />
      </div>
    </main>
  );
}
