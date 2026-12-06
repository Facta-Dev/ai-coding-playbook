// <app> - product sheet render-output tests (node, renderToString). The focus
// trap, Escape close, backdrop tap and reduced-motion slide are browser-only
// behaviors (useDialogFocus + useReducedMotion effects) and cannot fire under
// renderToString; the tests assert the dialog structure, the 10:4 banner
// carrier, the copy hierarchy and the conditional actions.
import { createElement } from "react";
import { renderToString } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { ProductSheet, type ProductSheetProps } from "../../../src/views/ui/ProductSheet";

const labels = { close: "Close", viewMore: "View more", buy: "Buy" };

function render(overrides: Partial<ProductSheetProps> = {}): string {
  return renderToString(
    createElement(ProductSheet, { isOpen: true, onClose: () => {}, labels, ...overrides }),
  );
}

describe("product sheet", () => {
  it("renders a dialog with aria attributes and the sheet chrome", () => {
    const html = render({ title: "Cortex" });
    expect(html).toContain('role="dialog"');
    expect(html).toContain('aria-modal="true"');
    expect(html).toContain("aria-labelledby=");
    expect(html).toContain('class="product-sheet"');
    expect(html).toContain('class="product-sheet-handle"');
  });

  it("renders the 10:4 banner carrier, title and the copy hierarchy", () => {
    const html = render({
      image: "/landing-assets/images/landing/im-ingest-v1.webp",
      title: "Ingest",
      hook: "Leads arrive scattered.",
      value: "Ingest pulls every channel together.",
      proof: "One pipeline, one source of truth.",
    });
    expect(html).toContain('class="product-sheet-banner"');
    expect(html).toContain("Ingest");
    expect(html).toContain("Leads arrive scattered.");
    expect(html).toContain("Ingest pulls every channel together.");
    expect(html).toContain("One pipeline, one source of truth.");
  });

  it("always renders Close and omits View more without an href", () => {
    const html = render();
    expect(html).toContain("Close");
    expect(html).not.toContain("View more");
    expect(html).not.toContain('class="product-sheet-view"');
  });

  it("renders View more only when href is set, as a noopener blank link", () => {
    const html = render({ href: "https://example.com/product" });
    expect(html).toContain("View more");
    expect(html).toContain('rel="noopener noreferrer"');
    expect(html).toContain('target="_blank"');
  });

  it("renders Buy only when contact is set", () => {
    expect(render()).not.toContain("Buy");
    expect(render({ contact: "mailto:hello@example.com" })).toContain("Buy");
  });

  it("falls back to the description when hook/value/proof are absent", () => {
    const html = render({ description: "A plain tagline." });
    expect(html).toContain("A plain tagline.");
  });

  it("renders nothing when closed", () => {
    const html = renderToString(
      createElement(ProductSheet, { isOpen: false, onClose: () => {}, labels }),
    );
    expect(html).toBe("");
  });
});
