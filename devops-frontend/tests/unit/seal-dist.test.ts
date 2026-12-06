// <app> - the seal contract (scripts/seal-dist.sh).
//
// The suite runs the seal against a fixture dist/ and asserts what the
// script writes, what it refuses, and its exit code. No network, no real
// deploy.
import { afterEach, describe, expect, it } from "vitest";
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";

const ROOT = path.resolve(import.meta.dirname, "..", "..");
const SEAL = path.join(ROOT, "scripts", "seal-dist.sh");

const tempDirs: string[] = [];

function makeFixtureDist(): string {
  const base = mkdtempSync(path.join(tmpdir(), "seal-dist-"));
  tempDirs.push(base);
  const dist = path.join(base, "dist");
  mkdirSync(path.join(dist, "assets"), { recursive: true });
  writeFileSync(path.join(dist, "index.html"), "<!doctype html><html></html>\n");
  writeFileSync(path.join(dist, "assets", "main-abc12345.js"), "console.log(1);\n");
  writeFileSync(path.join(dist, "config.json"), '{ "apiBaseUrl": "https://api.example.com" }\n');
  return dist;
}

function runSeal(dist: string): { status: number; stdout: string; stderr: string } {
  try {
    const stdout = execFileSync(
      "bash",
      [SEAL, "--dist", dist, "--version", "9.9.9", "--commit", "deadbee"],
      {
        cwd: ROOT,
        stdio: ["ignore", "pipe", "pipe"],
        encoding: "utf8",
      },
    );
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

describe("seal-dist", () => {
  it("writes version.json with the expected fields", () => {
    const dist = makeFixtureDist();
    const result = runSeal(dist);
    expect(result.status).toBe(0);
    const raw = JSON.parse(readFileSync(path.join(dist, "version.json"), "utf8")) as Record<
      string,
      unknown
    >;
    expect(raw["version"]).toBe("9.9.9");
    expect(raw["commit"]).toBe("deadbee");
    expect(typeof raw["builtAt"]).toBe("string");
    expect(String(raw["assetsManifest"])).toContain("assets/main-abc12345.js");
  });

  it("writes checksums.sha256 matching the real digests", () => {
    const dist = makeFixtureDist();
    expect(runSeal(dist).status).toBe(0);
    const lines = readFileSync(path.join(dist, "checksums.sha256"), "utf8")
      .split("\n")
      .filter((l) => l.trim() !== "");
    expect(lines.length).toBeGreaterThan(0);
    for (const line of lines) {
      const match = /^([0-9a-f]{64})\s+\.\/(.+)$/.exec(line);
      expect(match).not.toBeNull();
      const parts = (match as RegExpExecArray).slice(1) as [string, string];
      const digest = parts[0];
      const rel = parts[1];
      const actual = createHash("sha256")
        .update(readFileSync(path.join(dist, rel)))
        .digest("hex");
      expect(actual).toBe(digest);
    }
  });

  it("writes a parseable sbom.cdx.json", () => {
    const dist = makeFixtureDist();
    expect(runSeal(dist).status).toBe(0);
    const raw = JSON.parse(readFileSync(path.join(dist, "sbom.cdx.json"), "utf8")) as Record<
      string,
      unknown
    >;
    expect(raw["bomFormat"]).toBe("CycloneDX");
    expect(Array.isArray(raw["components"])).toBe(true);
  });

  it("exits nonzero when a secret is planted in the fixture dist", () => {
    const dist = makeFixtureDist();
    // Assembled at runtime: a committed credential-shaped literal would be a
    // real leak-guard hit in this very file.
    const planted = ["sk", "abcdefghij0123456789"].join("-");
    writeFileSync(path.join(dist, "leak.json"), `{"api_key":"${planted}"}`);
    const result = runSeal(dist);
    expect(result.status).not.toBe(0);
    expect(result.stderr).toContain("SECRET LEAK");
  });

  it("exits nonzero when an UNQUOTED secret is planted in the fixture dist", () => {
    const dist = makeFixtureDist();
    // Assembled at runtime: a committed credential-shaped literal would be a
    // real leak-guard hit in this very file.
    const value = ["Zx8Qv3Nm7Kd2Lp9Rt4Wc6Yb1Hs5Jf0", "Ga"].join("");
    writeFileSync(path.join(dist, "leak.txt"), `password: ${value}\n`);
    const result = runSeal(dist);
    expect(result.status).not.toBe(0);
    expect(result.stderr).toContain("SECRET LEAK");
  });

  it("exits nonzero when the fixture has no entrypoint", () => {
    const base = mkdtempSync(path.join(tmpdir(), "seal-dist-"));
    tempDirs.push(base);
    const dist = path.join(base, "dist");
    mkdirSync(dist, { recursive: true });
    expect(runSeal(dist).status).not.toBe(0);
  });
});
