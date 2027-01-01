// <app> - the runtime configuration contract.
//
// The build produces ONE artifact for every environment. The environment
// differences arrive at boot as /config.json, rendered by
// scripts/render-config.sh from config.template.json. This module is the
// only place that knows the shape of that file.
//
// Rules (PLAYBOOK_DEVOPS_FRONTEND 3.1, 3.2):
//   - the config is PUBLIC: it ships to every browser, so it contains no
//     secret by construction. A value that looks like a credential is
//     refused by the loader, not merely by convention.
//   - unknown keys are rejected: a typo in the template must fail the
//     boot loudly instead of silently disabling a feature.
//   - the boot fails fast on an invalid config: a half-configured SPA is
//     worse than a readable error state.

/** The build identity stamped into the artifact at seal time. */
export interface BuildInfo {
  readonly version: string;
  readonly commit: string;
}

/**
 * The runtime configuration. Every field is non-secret by construction:
 * public URLs, public identifiers and the build identity.
 */
export interface RuntimeConfig {
  readonly apiBaseUrl: string;
  readonly realtimeUrl: string;
  readonly flagsUrl: string;
  readonly tenantBranding: string;
  /** The PUBLIC DSN. Empty means "no error reporting configured". */
  readonly sentryPublicDsn: string;
  readonly build: BuildInfo;
}

export type ConfigResult =
  | { readonly ok: true; readonly config: RuntimeConfig }
  | { readonly ok: false; readonly error: string };

// The required fields. Every one of them must be a non-empty string.
const REQUIRED_CONFIG_KEYS = ["apiBaseUrl", "realtimeUrl", "flagsUrl", "tenantBranding"] as const;

// The optional fields. A missing or empty value means "not configured"
// (no error reporting), but the key must still be a string and must never
// carry a secret.
const OPTIONAL_CONFIG_KEYS = ["sentryPublicDsn"] as const;

const CONFIG_KEYS = [...REQUIRED_CONFIG_KEYS, ...OPTIONAL_CONFIG_KEYS] as const;

const BUILD_KEYS = ["version", "commit"] as const;

/**
 * Values that must never reach a public config file. The loader refuses
 * them; the render script refuses them too. This is a rail, not a
 * complete SAST - see docs/02-build-and-seal.md.
 */
const SECRET_SHAPES: readonly RegExp[] = [
  /-----BEGIN [A-Z ]*PRIVATE KEY-----/,
  /\b(?:sk|pk|ghp|gho|github_pat|xox[baprs])[-_][A-Za-z0-9_-]{16,}/,
  /\bAKIA[0-9A-Z]{16}\b/,
  /\beyJ[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}\b/,
];

function looksLikeSecret(value: string): boolean {
  return SECRET_SHAPES.some((shape) => shape.test(value));
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function readString(source: Record<string, unknown>, key: string): string | undefined {
  const value = source[key];
  if (typeof value !== "string") return undefined;
  if (value.trim() === "") return undefined;
  if (looksLikeSecret(value)) return undefined;
  return value;
}

/**
 * Parse an unknown value into a RuntimeConfig. Strict: an unknown key is
 * an error, a missing required field is an error, a secret-shaped value
 * is an error.
 */
export function parseConfig(raw: unknown): ConfigResult {
  if (!isRecord(raw)) {
    return { ok: false, error: "config is not a JSON object" };
  }

  const unknownKeys = Object.keys(raw).filter(
    (key) => !(CONFIG_KEYS as readonly string[]).includes(key) && key !== "build",
  );
  if (unknownKeys.length > 0) {
    return { ok: false, error: `unknown config key(s): ${unknownKeys.join(", ")}` };
  }

  const build = raw["build"];
  if (!isRecord(build)) {
    return { ok: false, error: "config.build is missing or not an object" };
  }
  const unknownBuildKeys = Object.keys(build).filter(
    (key) => !(BUILD_KEYS as readonly string[]).includes(key),
  );
  if (unknownBuildKeys.length > 0) {
    return { ok: false, error: `unknown config.build key(s): ${unknownBuildKeys.join(", ")}` };
  }

  const values: Record<string, string> = {};
  for (const key of REQUIRED_CONFIG_KEYS) {
    const value = readString(raw, key);
    if (value === undefined) {
      return { ok: false, error: `config.${key} is missing, empty or secret-shaped` };
    }
    values[key] = value;
  }

  for (const key of OPTIONAL_CONFIG_KEYS) {
    const value = raw[key];
    if (value === undefined) {
      return { ok: false, error: `config.${key} is missing` };
    }
    if (typeof value !== "string") {
      return { ok: false, error: `config.${key} is not a string` };
    }
    if (looksLikeSecret(value)) {
      return { ok: false, error: `config.${key} is secret-shaped` };
    }
    values[key] = value;
  }

  const version = readString(build, "version");
  const commit = readString(build, "commit");
  if (version === undefined || commit === undefined) {
    return { ok: false, error: "config.build.version and config.build.commit are required" };
  }

  return {
    ok: true,
    config: {
      apiBaseUrl: values["apiBaseUrl"] as string,
      realtimeUrl: values["realtimeUrl"] as string,
      flagsUrl: values["flagsUrl"] as string,
      tenantBranding: values["tenantBranding"] as string,
      sentryPublicDsn: values["sentryPublicDsn"] as string,
      build: { version, commit },
    },
  };
}

/**
 * Fetch and parse the runtime config. The fetch is `no-store`: the config
 * is the mutable entrypoint and must never be served from a stale cache.
 */
export async function loadConfig(
  fetchImpl: typeof fetch = fetch,
  url = "/config.json",
): Promise<ConfigResult> {
  let response: Response;
  try {
    response = await fetchImpl(url, { cache: "no-store", credentials: "omit" });
  } catch (cause) {
    return { ok: false, error: `config fetch failed: ${String(cause)}` };
  }
  if (!response.ok) {
    return { ok: false, error: `config fetch returned HTTP ${response.status}` };
  }
  let raw: unknown;
  try {
    raw = await response.json();
  } catch {
    return { ok: false, error: "config is not valid JSON" };
  }
  return parseConfig(raw);
}
