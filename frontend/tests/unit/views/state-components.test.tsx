// <app> - empty / error / skeleton render-output tests (node, renderToString).
import { createElement } from "react";
import { renderToString } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { Empty } from "../../../src/views/ui/Empty";
import { ErrorState } from "../../../src/views/ui/ErrorState";
import { TableSkeleton } from "../../../src/views/ui/Skeleton";

describe("Empty", () => {
  it("renders the title and description", () => {
    const html = renderToString(
      createElement(Empty, { title: "Nothing here", description: "No leads yet." }),
    );
    expect(html).toContain("Nothing here");
    expect(html).toContain("No leads yet.");
  });
});

describe("ErrorState", () => {
  it("announces as an alert and offers a retry", () => {
    const html = renderToString(createElement(ErrorState, { title: "Failed", onRetry: () => {} }));
    expect(html).toContain('role="alert"');
    expect(html).toContain("Failed");
    expect(html).toContain("Try again");
  });

  it("hides the retry button when no handler is given", () => {
    const html = renderToString(createElement(ErrorState, { title: "Failed" }));
    expect(html).toContain('role="alert"');
    expect(html).not.toContain("Try again");
  });
});

describe("TableSkeleton", () => {
  it("is decorative and mirrors the page size", () => {
    const html = renderToString(createElement(TableSkeleton, { rows: 10, columns: 4 }));
    expect(html).toContain('aria-hidden="true"');
    expect(html.match(/table-skeleton-row/g)).toHaveLength(10);
  });
});
