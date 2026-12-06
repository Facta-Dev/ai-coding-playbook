// <app> - the host-portability wall (PLAYBOOK_DEVOPS_FRONTEND rule 9).
//
// Host features belong to the deploy configuration, never to the
// application code: the same bundle ships to Cloudflare, AWS, Nginx and
// every other host. This test is the machine check behind that rule.
import { describe, expect, it } from "vitest";
import { readdir, readFile } from "node:fs/promises";
import path from "node:path";

const ROOT = path.resolve(import.meta.dirname, "..", "..");
const SRC = path.join(ROOT, "src");

/** Host SDKs that would bind the bundle to one provider. */
const HOST_SDKS = [
  "wrangler",
  "@cloudflare/workers-types",
  "next",
  "@vercel/node",
  "@netlify/functions",
  "firebase",
  "firebase-admin",
  "@aws-sdk/client-s3",
  "@aws-sdk/client-cloudfront",
  "@azure/static-web-apps-cli",
  "googleapis",
];

async function sourceFiles(dir: string): Promise<string[]> {
  const out: string[] = [];
  const entries = await readdir(dir, { withFileTypes: true });
  for (const entry of entries) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      out.push(...(await sourceFiles(full)));
    } else if (entry.name.endsWith(".ts")) {
      out.push(full);
    }
  }
  return out.sort();
}

describe("host portability", () => {
  it("src/ imports no host SDK", async () => {
    const files = await sourceFiles(SRC);
    expect(files.length).toBeGreaterThan(0);
    for (const file of files) {
      const source = await readFile(file, "utf8");
      for (const sdk of HOST_SDKS) {
        expect(source, `${path.relative(ROOT, file)} imports ${sdk}`).not.toContain(
          `from "${sdk}"`,
        );
        expect(source, `${path.relative(ROOT, file)} imports ${sdk}`).not.toContain(
          `from '${sdk}'`,
        );
      }
    }
  });

  it("src/ hardcodes no absolute host URL", async () => {
    const files = await sourceFiles(SRC);
    for (const file of files) {
      const source = await readFile(file, "utf8");
      const urls = source.match(/https?:\/\/[a-z0-9.-]+\.[a-z]{2,}/gi) ?? [];
      expect(urls, `${path.relative(ROOT, file)} hardcodes a host URL`).toEqual([]);
    }
  });

  it("src/ does not read the process environment", async () => {
    const files = await sourceFiles(SRC);
    for (const file of files) {
      const source = await readFile(file, "utf8");
      expect(source, `${path.relative(ROOT, file)} reads process.env`).not.toContain("process.env");
    }
  });
});
