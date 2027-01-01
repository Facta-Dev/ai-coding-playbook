// <app> - the runtime config render contract (scripts/render-config.sh).
//
// The suite renders a config from the template and asserts the schema
// validation, the fail-closed behaviour and the refusal of a secret-shaped
// value. It also pins the renderer's schema against the browser parser's,
// so the two cannot drift. No network, no real deploy.
import { afterEach, describe, expect, it } from "vitest";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";

const ROOT = path.resolve(import.meta.dirname, "..", "..");
const RENDER = path.join(ROOT, "scripts", "render-config.sh");

const tempDirs: string[] = [];

const VALID_ENV = {
  API_BASE_URL: "https://api.example.com",
  REALTIME_URL: "wss://realtime.example.com",
  FLAGS_URL: "https://api.example.com/flags",
  TENANT_BRANDING: "default",
  APP_VERSION: "1.2.3",
  GIT_COMMIT: "abc1234",
} as const;

interface RenderResult {
  status: number;
  stdout: string;
  stderr: string;
}

function render(env: Record<string, string>): RenderResult {
  const base = mkdtempSync(path.join(tmpdir(), "render-config-"));
  tempDirs.push(base);
  try {
    const stdout = execFileSync("bash", [RENDER, "staging"], {
      cwd: ROOT,
      env: { ...process.env, ...env, OUT_DIR: base },
      stdio: ["ignore", "pipe", "pipe"],
      encoding: "utf8",
    });
    return { status: 0, stdout, stderr: "" };
  } catch (error) {
    const e = error as { status?: number; stdout?: string; stderr?: string };
    return { status: e.status ?? 1, stdout: e.stdout ?? "", stderr: e.stderr ?? "" };
  }
}

afterEach(() => {
  while (tempDirs.length > 0) {
    const dir = tempDirs.pop();
    if (dir) rmSync(dir, { recursive: true, force: true });
  }
});

describe("render-config", () => {
  it("renders a schema-valid config.json from a valid environment", () => {
    const base = mkdtempSync(path.join(tmpdir(), "render-config-"));
    tempDirs.push(base);
    // The template and the script live in the repo; the output goes to the
    // temp dir so the repository's own dist/ is untouched.
    const result = execFileSync("bash", [RENDER, "staging"], {
      cwd: ROOT,
      env: { ...process.env, ...VALID_ENV, OUT_DIR: base },
      stdio: ["ignore", "pipe", "pipe"],
      encoding: "utf8",
    });
    expect(result).toContain("render-config");
    const raw = JSON.parse(readFileSync(path.join(base, "config.json"), "utf8")) as Record<
      string,
      unknown
    >;
    expect(raw["apiBaseUrl"]).toBe(VALID_ENV.API_BASE_URL);
    expect(raw["realtimeUrl"]).toBe(VALID_ENV.REALTIME_URL);
    expect(raw["flagsUrl"]).toBe(VALID_ENV.FLAGS_URL);
    expect(raw["tenantBranding"]).toBe(VALID_ENV.TENANT_BRANDING);
    const build = raw["build"] as Record<string, unknown>;
    expect(build["version"]).toBe(VALID_ENV.APP_VERSION);
    expect(build["commit"]).toBe(VALID_ENV.GIT_COMMIT);
  });

  it("fails closed when a required field is missing", () => {
    const env: Record<string, string> = { ...VALID_ENV };
    delete env["API_BASE_URL"];
    const result = render(env);
    expect(result.status).not.toBe(0);
    expect(result.stderr).toContain("API_BASE_URL");
  });

  it("refuses a secret-shaped value", () => {
    // Assembled at runtime: a committed credential-shaped literal would be a
    // real leak-guard hit in this very file.
    const planted = ["sk", "abcdefghij0123456789"].join("-");
    const result = render({ ...VALID_ENV, TENANT_BRANDING: planted });
    expect(result.status).not.toBe(0);
    expect(result.stderr).toMatch(/secret/i);
  });

  it("refuses a non-absolute API base URL", () => {
    const result = render({ ...VALID_ENV, API_BASE_URL: "/api" });
    expect(result.status).not.toBe(0);
    expect(result.stderr).toContain("API_BASE_URL");
  });
});

// The shell renderer and the browser parser must enforce the SAME schema: a
// config the renderer accepts is a config the browser accepts. These three
// lists - the template, the renderer and the parser - are pinned against each
// other so a field added to one and forgotten in another fails the build.
describe("the renderer and the browser parser enforce the same schema", () => {
  const parser = readFileSync(path.join(ROOT, "src", "config.ts"), "utf8");
  const renderer = readFileSync(path.join(ROOT, "scripts", "render-config.sh"), "utf8");
  const template = JSON.parse(
    readFileSync(path.join(ROOT, "config.template.json"), "utf8"),
  ) as Record<string, unknown>;

  /** The quoted strings of the first list matching `pattern`. */
  function quotedList(source: string, pattern: RegExp): string[] {
    const match = pattern.exec(source);
    expect(match, `no list matched ${String(pattern)}`).not.toBeNull();
    const body = (match as RegExpExecArray)[1] ?? "";
    return [...body.matchAll(/"([^"]+)"/g)].map((m) => m[1] ?? "");
  }

  const parserKeys = [
    ...quotedList(parser, /const REQUIRED_CONFIG_KEYS = \[([^\]]*)\]/),
    ...quotedList(parser, /const OPTIONAL_CONFIG_KEYS = \[([^\]]*)\]/),
    "build",
  ];
  const rendererKeys = quotedList(renderer, /const allowed = \[([^\]]*)\]/);
  const templateKeys = Object.keys(template);

  it("renders and parses the same top-level keys", () => {
    expect([...rendererKeys].sort()).toEqual([...parserKeys].sort());
    expect([...templateKeys].sort()).toEqual([...parserKeys].sort());
  });

  it("renders and parses the same build keys", () => {
    const parserBuild = quotedList(parser, /const BUILD_KEYS = \[([^\]]*)\]/);
    const rendererBuild = quotedList(renderer, /const buildAllowed = \[([^\]]*)\]/);
    const templateBuild = Object.keys(template["build"] ?? {});
    expect([...rendererBuild].sort()).toEqual([...parserBuild].sort());
    expect([...templateBuild].sort()).toEqual([...parserBuild].sort());
  });

  it("requires the same fields in the renderer and in the parser", () => {
    const parserRequired = quotedList(parser, /const REQUIRED_CONFIG_KEYS = \[([^\]]*)\]/);
    const match = /for required in ([A-Z_ ]+); do/.exec(renderer);
    expect(match, "the renderer has no required-variable loop").not.toBeNull();
    const rendererRequired = (match?.[1] ?? "").trim().split(/\s+/).filter(Boolean);
    const expected = parserRequired.map((key) =>
      key.replace(/([a-z0-9])([A-Z])/g, "$1_$2").toUpperCase(),
    );
    expect([...rendererRequired].sort()).toEqual([...expected].sort());
  });
});
