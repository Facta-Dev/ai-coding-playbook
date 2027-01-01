// <app> - an encapsulated, responsive D3 funnel chart (PLAYBOOK_FRONTEND §6.2,
// §7.3): d3 supplies the scale MATH only; React renders the SVG declaratively
// (no d3-selection / d3-axis / d3-transition mutation). Colors resolve to the
// `--color-chart-1..8` CSS vars via `seriesColor`, hover is React state, and the
// chart is accessible (`role="img"` + `<title>`/`<desc>` + a visually-hidden data
// table) with a graceful empty state.
import { useId, useMemo, useState } from "react";
import { scaleBand, scaleLinear } from "d3-scale";

import { type ChartDatum } from "../../../core/types";
import {
  CHART_VARS,
  DEFAULT_CHART_HEIGHT,
  DEFAULT_MARGIN,
  defaultNumberFormat,
  seriesColor,
  type ChartMargin,
} from "./chart-primitives";
import { ChartDataTable, ChartEmpty, ChartTooltip } from "./chart-shell";
import { useChartSize } from "./use-chart-size";

export interface FunnelConversionD3ChartProps {
  readonly data: readonly ChartDatum[];
  readonly ariaLabel: string;
  readonly height?: number;
  readonly emptyMessage?: string;
}

export function FunnelConversionD3Chart({
  data,
  ariaLabel,
  height = DEFAULT_CHART_HEIGHT,
  emptyMessage = "No data",
}: FunnelConversionD3ChartProps) {
  const [ref, { width }] = useChartSize<HTMLDivElement>();
  const titleId = useId();
  const descId = useId();
  const [activeIndex, setActiveIndex] = useState<number | null>(null);

  const m: ChartMargin = DEFAULT_MARGIN;
  const innerWidth = Math.max(0, width - m.left - m.right);
  const innerHeight = Math.max(0, height - m.top - m.bottom);

  const bars = useMemo(() => data.filter((d) => Number.isFinite(d.value)), [data]);

  const scales = useMemo(() => {
    if (bars.length === 0) return null;
    const x = scaleBand<string>()
      .domain(bars.map((d) => d.label))
      .range([0, innerWidth])
      .padding(0.24);
    const maxValue = bars.reduce((acc, d) => Math.max(acc, d.value), 0);
    const y = scaleLinear()
      .domain([0, maxValue === 0 ? 1 : maxValue])
      .nice()
      .range([innerHeight, 0]);
    return { x, y };
  }, [bars, innerWidth, innerHeight]);

  if (bars.length === 0 || width === 0) {
    return (
      <div ref={ref} className="funnel-chart" style={{ height }}>
        <ChartEmpty message={emptyMessage} />
      </div>
    );
  }

  const active = activeIndex !== null ? bars[activeIndex] : undefined;
  const bandwidth = scales?.x.bandwidth() ?? 0;

  return (
    <div ref={ref} className="funnel-chart" style={{ height }}>
      <svg
        role="img"
        aria-labelledby={`${titleId} ${descId}`}
        width={width}
        height={height}
        className="funnel-chart-svg"
        onPointerLeave={() => setActiveIndex(null)}
      >
        <title id={titleId}>{ariaLabel}</title>
        <desc id={descId}>Conversion funnel across stages, ordered left to right.</desc>

        <g transform={`translate(${m.left},${m.top})`}>
          {scales?.y.ticks(5).map((t) => (
            <g key={`y-${t}`} transform={`translate(0,${scales.y(t)})`}>
              <line x1={0} x2={innerWidth} stroke={CHART_VARS.grid} strokeWidth={1} />
              <text x={-8} dy="0.32em" textAnchor="end" fontSize={10} fill={CHART_VARS.textMuted}>
                {defaultNumberFormat(t)}
              </text>
            </g>
          ))}

          <line x1={0} x2={innerWidth} y1={innerHeight} y2={innerHeight} stroke={CHART_VARS.axis} strokeWidth={1} />

          {scales &&
            bars.map((d, i) => {
              const bx = scales.x(d.label) ?? 0;
              const by = scales.y(Math.max(0, d.value));
              const barHeight = Math.max(0, innerHeight - by);
              const isActive = activeIndex === i;
              return (
                <g key={d.label}>
                  <rect
                    x={bx}
                    y={by}
                    width={bandwidth}
                    height={barHeight}
                    rx={6}
                    fill={seriesColor(i)}
                    opacity={isActive ? 1 : 0.85}
                    onPointerEnter={() => setActiveIndex(i)}
                  />
                  <text
                    x={bx + bandwidth / 2}
                    y={innerHeight + 16}
                    textAnchor="middle"
                    fontSize={10}
                    fill={CHART_VARS.textMuted}
                  >
                    {d.label}
                  </text>
                </g>
              );
            })}
        </g>
      </svg>

      {active && scales && (
        <ChartTooltip
          x={m.left + (scales.x(active.label) ?? 0) + bandwidth / 2}
          y={m.top + scales.y(Math.max(0, active.value)) - 6}
        >
          {active.label}: {defaultNumberFormat(active.value)}
        </ChartTooltip>
      )}

      <ChartDataTable
        caption={ariaLabel}
        columns={[{ header: "Stage" }, { header: "Leads" }]}
        rows={bars.map((d) => [d.label, defaultNumberFormat(d.value)])}
      />
    </div>
  );
}
