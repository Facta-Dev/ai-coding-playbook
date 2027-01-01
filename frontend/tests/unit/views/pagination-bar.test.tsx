// <app> - pagination bar render-output tests (node, renderToString). The
// windowing math is pure (core/pagination.pageWindow) and covered separately;
// these assert the accessible/disabled shell.
import { createElement } from "react";
import { renderToString } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { PaginationBar, type PaginationBarProps } from "../../../src/views/ui/PaginationBar";

function render(overrides: Partial<PaginationBarProps> = {}): string {
  const props: PaginationBarProps = {
    page: 1,
    pageSize: 10,
    totalItems: 100,
    hasNext: true,
    isLoading: false,
    onPage: () => {},
    onPageSize: () => {},
    ...overrides,
  };
  return renderToString(createElement(PaginationBar, props));
}

describe("pagination bar", () => {
  it("marks the active page and shows the page count", () => {
    const html = render({ page: 3, pageSize: 10, totalItems: 100 });
    expect(html).toContain('aria-current="page"');
    expect(html).toContain("3 / 10");
  });

  it("windows the numbered chips and shows an ellipsis on a long list", () => {
    const html = render({ page: 25, pageSize: 10, totalItems: 500 });
    expect(html).toContain("...");
    // Only a window of chips is rendered, not all 50 pages.
    expect(html.match(/aria-label="Page \d+"/g)?.length).toBeLessThan(50);
  });

  it("disables the controls while loading", () => {
    const html = render({ page: 3, isLoading: true });
    expect(html).toContain('disabled=""');
  });

  it("disables prev on the first page", () => {
    const html = render({ page: 1, hasNext: true });
    // The Previous button carries a disabled attribute at the bound.
    expect(html).toMatch(/disabled=""[^>]*aria-label="Previous"|aria-label="Previous"[^>]*disabled=""/);
  });
});
