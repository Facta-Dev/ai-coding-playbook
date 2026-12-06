// <app> - funnel chart render-output tests. Rendered to a string with
// react-dom/server in node, so the ResizeObserver effect does not run (no DOM);
// the test asserts the accessible shell the declarative SVG renders: role="img"
// + title, the sr-only data table, and the empty state. Tooltip hover is React
// pointer state and cannot fire under renderToString; it is covered indirectly
// by the declarative structure (rect onPointerEnter).
import { createElement } from "react";
import { renderToString } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { FunnelConversionD3Chart } from "../../../src/views/ui/charts/FunnelConversionD3Chart";

const DATA = [
  { label: "new", value: 5 },
  { label: "won", value: 2 },
];

describe("funnel conversion chart", () => {
  it("renders an accessible image with the chart name and a data table", () => {
    const html = renderToString(
      createElement(FunnelConversionD3Chart, { data: DATA, ariaLabel: "Leads by stage" }),
    );
    expect(html).toContain('role="img"');
    expect(html).toContain("Leads by stage");
    // The sr-only data table mirrors the series (WCAG data alternative).
    expect(html).toContain("chart-data-table");
    expect(html).toContain("Stage");
    expect(html).toContain('scope="col"');
  });

  it("renders the empty state when there is no data", () => {
    const html = renderToString(
      createElement(FunnelConversionD3Chart, { data: [], ariaLabel: "Leads by stage" }),
    );
    expect(html).toContain('role="img"');
    expect(html).toContain("No data");
  });
});
