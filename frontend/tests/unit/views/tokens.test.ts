// <app> - design-token contrast tests (PLAYBOOK_FRONTEND §2). Pure hex
// parsing: reads src/styles.css as text, extracts the token values, and checks
// the WCAG 2.x contrast ratio between the foreground/background pairs. No DOM,
// no browser — a headless guard that the shipped palette clears AA (>= 4.5:1).
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

const CSS = readFileSync(new URL("../../../src/styles.css", import.meta.url), "utf8");

/** The first hex value assigned to a custom property (the :root light value). */
function tokenHex(css: string, name: string): string {
  const match = new RegExp(`${name}\\s*:\\s*(#[0-9a-fA-F]{3,8})`).exec(css);
  if (!match) throw new Error(`token not found: ${name}`);
  return match[1] as string;
}

/** The body of the [data-theme="dark"] block, for dark-theme contrast checks. */
function darkBlock(css: string): string {
  const match = /\[data-theme="dark"\]\s*\{([^}]*)\}/.exec(css);
  if (!match) throw new Error("dark theme block not found");
  return match[1] as string;
}

function srgbToLinear(channel: number): number {
  const s = channel / 255;
  return s <= 0.03928 ? s / 12.92 : Math.pow((s + 0.055) / 1.055, 2.4);
}

function relativeLuminance(hex: string): number {
  const value = parseInt(hex.slice(1), 16);
  const r = srgbToLinear((value >> 16) & 255);
  const g = srgbToLinear((value >> 8) & 255);
  const b = srgbToLinear(value & 255);
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function contrastRatio(a: string, b: string): number {
  const la = relativeLuminance(a);
  const lb = relativeLuminance(b);
  const lighter = Math.max(la, lb);
  const darker = Math.min(la, lb);
  return (lighter + 0.05) / (darker + 0.05);
}

describe("design tokens", () => {
  it("brand primary foreground clears AA on primary (>= 4.5:1)", () => {
    const ratio = contrastRatio(
      tokenHex(CSS, "--color-brand-primary-foreground"),
      tokenHex(CSS, "--color-brand-primary"),
    );
    expect(ratio).toBeGreaterThanOrEqual(4.5);
  });

  it("text clears AA on the light background (>= 4.5:1)", () => {
    const ratio = contrastRatio(
      tokenHex(CSS, "--color-text-primary"),
      tokenHex(CSS, "--color-background"),
    );
    expect(ratio).toBeGreaterThanOrEqual(4.5);
  });

  it("text clears AA on the dark background (>= 4.5:1)", () => {
    const dark = darkBlock(CSS);
    const ratio = contrastRatio(
      tokenHex(dark, "--color-text-primary"),
      tokenHex(dark, "--color-background"),
    );
    expect(ratio).toBeGreaterThanOrEqual(4.5);
  });
});
