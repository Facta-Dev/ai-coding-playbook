// <app> - chart shell: the shared empty/table/tooltip surfaces every declarative
// chart composes (PLAYBOOK_FRONTEND §6.2). `ChartDataTable` is the visually-hidden
// data alternative that mirrors the SVG series, so assistive tech reaches the
// underlying numbers even though the SVG is `role="img"` (WCAG: chart =
// role="img" + a real data alternative).

import { type ReactNode } from "react";

import { CHART_VARS } from "./chart-primitives";

/** Graceful empty state shared by every chart. */
export function ChartEmpty({
  message = "No data",
  className = "",
}: {
  message?: string;
  className?: string;
}) {
  return (
    <div role="img" aria-label={message} className={`chart-empty ${className}`.trim()}>
      {message}
    </div>
  );
}

export interface ChartTableColumn {
  /** Column header text. */
  readonly header: string;
}

/** The screen-reader-only clip style, inlined (no styles.css edit). */
const SR_ONLY: React.CSSProperties = {
  position: "absolute",
  width: "1px",
  height: "1px",
  padding: 0,
  margin: "-1px",
  overflow: "hidden",
  clip: "rect(0 0 0 0)",
  whiteSpace: "nowrap",
  border: 0,
};

/**
 * A visually-hidden table mirroring the chart's series. The first column of
 * each row is a `scope="row"` header so the row labels are announced.
 */
export function ChartDataTable({
  caption,
  columns,
  rows,
}: {
  caption: string;
  columns: readonly ChartTableColumn[];
  rows: readonly (readonly ReactNode[])[];
}) {
  return (
    <table className="chart-data-table" style={SR_ONLY}>
      <caption>{caption}</caption>
      <thead>
        <tr>
          {columns.map((col, i) => (
            <th key={i} scope="col">
              {col.header}
            </th>
          ))}
        </tr>
      </thead>
      <tbody>
        {rows.map((row, ri) => (
          <tr key={ri}>
            {row.map((cell, ci) =>
              ci === 0 ? (
                <th key={ci} scope="row">
                  {cell}
                </th>
              ) : (
                <td key={ci}>{cell}</td>
              ),
            )}
          </tr>
        ))}
      </tbody>
    </table>
  );
}

/**
 * Absolutely-positioned tooltip surface, positioned by the caller via inline
 * `left`/`top` (clamped to the chart box by the caller).
 */
export function ChartTooltip({
  x,
  y,
  children,
}: {
  x: number;
  y: number;
  children: ReactNode;
}) {
  return (
    <div
      role="presentation"
      className="chart-tooltip"
      style={{
        position: "absolute",
        left: x,
        top: y,
        transform: "translate(-50%, -100%)",
        pointerEvents: "none",
        whiteSpace: "nowrap",
        backgroundColor: CHART_VARS.tooltipBg,
        borderColor: CHART_VARS.tooltipBorder,
        borderWidth: "1px",
        borderStyle: "solid",
        padding: "2px 8px",
      }}
    >
      {children}
    </div>
  );
}
