// <app> - the browser entry point.
//
// Boot order (PLAYBOOK_DEVOPS_FRONTEND Appendix G):
//   1. fetch /config.json with `cache: no-store`;
//   2. validate it against the schema; an invalid config is a readable
//      error state, never a half-configured app;
//   3. mount the shell;
//   4. start the version watcher and clear the chunk-recovery guard.
//
// This file is intentionally tiny. The shipped SPA is a deploy-kit
// fixture: it exercises the runtime-config, version-polling and
// chunk-recovery paths, which is what the deploy contract needs. The real
// client layer lives in the frontend/ kit (ADR 0003).
import { loadConfig, type RuntimeConfig } from "./config";
import { clearChunkRecoveryGuard } from "./chunk-recovery";
import { startVersionWatcher } from "./version";
import "./styles.css";

const root = document.getElementById("root");

function renderError(message: string): void {
  if (!root) return;
  root.innerHTML = "";
  const box = document.createElement("div");
  box.className = "boot-error";
  box.setAttribute("role", "alert");
  const heading = document.createElement("h1");
  heading.textContent = "This application cannot start";
  const detail = document.createElement("p");
  detail.textContent = message;
  box.append(heading, detail);
  root.append(box);
}

function renderShell(config: RuntimeConfig): void {
  if (!root) return;
  root.innerHTML = "";
  const banner = document.createElement("div");
  banner.className = "version-banner";
  banner.hidden = true;
  banner.id = "version-banner";

  const app = document.createElement("main");
  app.className = "app";
  const heading = document.createElement("h1");
  heading.textContent = config.tenantBranding;
  const meta = document.createElement("p");
  meta.className = "app-meta";
  meta.textContent = `version ${config.build.version} (${config.build.commit}) - api ${config.apiBaseUrl}`;
  app.append(heading, meta);

  root.append(banner, app);
}

async function boot(): Promise<void> {
  const result = await loadConfig();
  if (!result.ok) {
    renderError(result.error);
    return;
  }

  const config = result.config;
  renderShell(config);
  clearChunkRecoveryGuard();

  startVersionWatcher({
    currentVersion: config.build.version,
    onAction: (action): void => {
      const banner = document.getElementById("version-banner");
      if (!banner) return;
      if (action.kind === "force-refresh") {
        location.reload();
        return;
      }
      if (action.kind !== "offer-refresh") return;
      banner.hidden = false;
      banner.textContent = `A new version (${action.latest}) is available. Reload to update.`;
    },
  });
}

void boot();
