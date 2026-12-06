// <app> - the smoke contract (scripts/smoke.sh).
//
// The suite asserts the argument contract and the probe list without
// touching the network: the argument-level failures are deterministic, and
// the probe list is asserted from the script source.
import { describe, expect, it } from "vitest";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import path from "node:path";

const ROOT = path.resolve(import.meta.dirname, "..", "..");
const SMOKE = path.join(ROOT, "scripts", "smoke.sh");

function run(args: string[]): { status: number; stdout: string; stderr: string } {
  try {
    const stdout = execFileSync("bash", [SMOKE, ...args], {
      cwd: ROOT,
      stdio: ["ignore", "pipe", "pipe"],
      encoding: "utf8",
    });
    return { status: 0, stdout, stderr: "" };
  } catch (error) {
    const e = error as { status?: number; stdout?: string; stderr?: string };
    return { status: e.status ?? 1, stdout: e.stdout ?? "", stderr: e.stderr ?? "" };
  }
}

describe("smoke", () => {
  it("requires a base URL", () => {
    const result = run([]);
    expect(result.status).not.toBe(0);
    expect(result.stderr).toContain("--base-url");
  });

  it("exits nonzero on an unreachable host", () => {
    const result = run(["--base-url", "http://127.0.0.1:1"]);
    expect(result.status).not.toBe(0);
    expect(result.stderr).toContain("smoke:");
  });

  it("issues the expected probes", () => {
    const source = readFileSync(SMOKE, "utf8");
    for (const probe of [
      '"/"',
      '"/config.json"',
      '"/version.json"',
      '"/.well-known/security.txt"',
    ]) {
      expect(source, `the ${probe} probe is missing`).toContain(probe);
    }
    // The SPA fallback probe and the asset probe.
    expect(source).toContain("/assets/");
    expect(source).toContain("/this/deep/path/does/not/exist-9f3a");
  });

  it("checks the security headers and the immutable cache header", () => {
    const source = readFileSync(SMOKE, "utf8");
    for (const header of ["X-Content-Type-Options", "Referrer-Policy", "Content-Security-Policy"]) {
      expect(source, `the ${header} check is missing`).toContain(header);
    }
    expect(source).toContain("immutable");
  });
});
