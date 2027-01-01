// <app> - the sealed artifact contract (PLAYBOOK_DEVOPS_FRONTEND section 3.1).
//
// The suite builds the artifact once, seals it, and asserts the shape a
// host may rely on: the entrypoint, the content-hashed assets, the rendered
// config, the version stamp, the shipped host rules, and the absence of a
// served source map, a leaked source file and a secret-shaped value.
import { beforeAll, describe, expect, it } from "vitest";
import { execFileSync } from "node:child_process";
import { readdirSync, readFileSync, statSync } from "node:fs";
import path from "node:path";

const ROOT = path.resolve(import.meta.dirname, "..", "..");
const DIST = path.join(ROOT, "dist");

function listFiles(dir: string, prefix = ""): string[] {
  const out: string[] = [];
  for (const entry of readdirSync(dir)) {
    const full = path.join(dir, entry);
    const rel = prefix ? `${prefix}/${entry}` : entry;
    if (statSync(full).isDirectory()) {
      out.push(...listFiles(full, rel));
    } else {
      out.push(rel);
    }
  }
  return out.sort();
}

beforeAll(() => {
  // The build and the seal are prerequisites: the contract is about the
  // sealed bytes a host would publish.
  execFileSync("pnpm", ["run", "build"], { cwd: ROOT, stdio: "pipe" });
  execFileSync(
    "bash",
    [path.join(ROOT, "scripts", "seal-dist.sh"), "--version", "1.2.3", "--commit", "abc1234"],
    { cwd: ROOT, stdio: "pipe" },
  );
}, 180_000);

describe("the sealed artifact", () => {
  it("carries the entrypoint", () => {
    expect(statSync(path.join(DIST, "index.html")).isFile()).toBe(true);
  });

  it("places the built assets under assets/ with content-hashed names", () => {
    const assets = listFiles(path.join(DIST, "assets")).filter((f) => f.endsWith(".js"));
    expect(assets.length).toBeGreaterThan(0);
    for (const asset of assets) {
      expect(asset, `${asset} is not content-hashed`).toMatch(/-[A-Za-z0-9_-]{8,}\.js$/);
    }
  });

  it("ships the host rules and the public files", () => {
    for (const rel of ["_headers", "_redirects", "robots.txt", ".well-known/security.txt"]) {
      expect(statSync(path.join(DIST, rel)).isFile(), `${rel} is missing`).toBe(true);
    }
  });

  it("carries a valid version.json", () => {
    const raw = JSON.parse(readFileSync(path.join(DIST, "version.json"), "utf8")) as Record<
      string,
      unknown
    >;
    expect(raw["version"]).toBe("1.2.3");
    expect(raw["commit"]).toBe("abc1234");
    expect(typeof raw["builtAt"]).toBe("string");
    expect(typeof raw["assetsManifest"]).toBe("string");
  });

  it("carries checksums that match the real digests", async () => {
    const { createHash } = await import("node:crypto");
    const lines = readFileSync(path.join(DIST, "checksums.sha256"), "utf8")
      .split("\n")
      .filter((l) => l.trim() !== "");
    expect(lines.length).toBeGreaterThan(0);
    for (const line of lines) {
      const match = /^([0-9a-f]{64})\s+\.\/(.+)$/.exec(line);
      expect(match, `unparseable checksum line: ${line}`).not.toBeNull();
      const parts = (match as RegExpExecArray).slice(1) as [string, string];
      const digest = parts[0];
      const rel = parts[1];
      const actual = createHash("sha256")
        .update(readFileSync(path.join(DIST, rel)))
        .digest("hex");
      expect(actual, `checksum mismatch for ${rel}`).toBe(digest);
    }
  });

  it("carries a parseable SBOM", () => {
    const raw = JSON.parse(readFileSync(path.join(DIST, "sbom.cdx.json"), "utf8")) as Record<
      string,
      unknown
    >;
    expect(raw["bomFormat"]).toBe("CycloneDX");
    expect(Array.isArray(raw["components"])).toBe(true);
  });

  it("serves no source map", () => {
    const maps = listFiles(DIST).filter((f) => f.endsWith(".map"));
    expect(maps, `source maps are published: ${maps.join(", ")}`).toEqual([]);
  });

  it("leaks no source file", () => {
    const offenders = listFiles(DIST).filter(
      (f) =>
        f.endsWith(".ts") ||
        f.endsWith(".tsx") ||
        f.includes("config.template") ||
        f.includes(".env"),
    );
    expect(offenders, `source files are published: ${offenders.join(", ")}`).toEqual([]);
  });

  it("carries no secret-shaped value in any JSON", () => {
    const jsonFiles = listFiles(DIST).filter((f) => f.endsWith(".json"));
    for (const rel of jsonFiles) {
      const source = readFileSync(path.join(DIST, rel), "utf8");
      expect(source, `${rel} carries a private key`).not.toMatch(
        /-----BEGIN [A-Z ]*PRIVATE KEY-----/,
      );
      expect(source, `${rel} carries a credential-shaped value`).not.toMatch(
        /\b(sk|ghp|xox[baprs])[-_][A-Za-z0-9_-]{16,}/,
      );
      expect(source, `${rel} carries an AWS access key id`).not.toMatch(/\bAKIA[0-9A-Z]{16}\b/);
    }
  });
});
