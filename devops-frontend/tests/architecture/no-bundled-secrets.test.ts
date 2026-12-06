// <app> - nothing secret is committed where the browser can read it.
//
// The bundle is public: everything under src/ ships to every visitor, and
// everything under public/ is copied verbatim into dist/. A credential-shaped
// literal in either place is a BLOCK.
import { describe, expect, it } from "vitest";
import { readdir, readFile } from "node:fs/promises";
import path from "node:path";

const ROOT = path.resolve(import.meta.dirname, "..", "..");

const SECRET_PATTERNS: ReadonlyArray<readonly [string, RegExp]> = [
  ["private key", /-----BEGIN [A-Z ]*PRIVATE KEY-----/],
  ["openai-style key", /\bsk-[A-Za-z0-9_-]{20,}\b/],
  ["github token", /\bghp_[A-Za-z0-9]{30,}\b/],
  ["aws access key id", /\bAKIA[0-9A-Z]{16}\b/],
  ["jwt", /\beyJ[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}\b/],
  [
    "assigned credential",
    /(password|passwd|secret|api_key|apikey|access_token|bearer)\s*[:=]\s*["'][A-Za-z0-9+/=_-]{16,}["']/i,
  ],
];

async function filesUnder(dir: string): Promise<string[]> {
  const out: string[] = [];
  let entries;
  try {
    entries = await readdir(dir, { withFileTypes: true });
  } catch {
    return out;
  }
  for (const entry of entries) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      out.push(...(await filesUnder(full)));
    } else {
      out.push(full);
    }
  }
  return out.sort();
}

describe("no bundled secrets", () => {
  it("src/ carries no credential-shaped literal", async () => {
    const files = await filesUnder(path.join(ROOT, "src"));
    expect(files.length).toBeGreaterThan(0);
    for (const file of files) {
      const source = await readFile(file, "utf8");
      for (const [label, pattern] of SECRET_PATTERNS) {
        expect(source.match(pattern), `${path.relative(ROOT, file)} carries a ${label}`).toBeNull();
      }
    }
  });

  it("public/ carries no credential-shaped literal", async () => {
    const files = await filesUnder(path.join(ROOT, "public"));
    expect(files.length).toBeGreaterThan(0);
    for (const file of files) {
      const source = await readFile(file, "utf8");
      for (const [label, pattern] of SECRET_PATTERNS) {
        expect(source.match(pattern), `${path.relative(ROOT, file)} carries a ${label}`).toBeNull();
      }
    }
  });

  it("the runtime config template carries no credential-shaped literal", async () => {
    const source = await readFile(path.join(ROOT, "config.template.json"), "utf8");
    for (const [label, pattern] of SECRET_PATTERNS) {
      expect(source.match(pattern), `config.template.json carries a ${label}`).toBeNull();
    }
  });
});
