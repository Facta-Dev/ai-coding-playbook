// <app> - chart primitives: the shared vocabulary for the declarative D3 charts
// (PLAYBOOK_FRONTEND §6.2, §7.3). d3 supplies the scale MATH only; React renders
// the SVG, so there is no d3-selection / d3-axis / d3-transition imperative
// mutation. Every color is a semantic CSS variable, never a raw hex, so a chart
// follows the theme and there is exactly one source of truth for the palette.

/** Inset around the plotting area, in px. */
export interface ChartMargin {
  readonly top: number;
  readonly right: number;
  readonly bottom: number;
  readonly left: number;
}

/** Semantic tokens reused for chart chrome (grid, axis, text, tooltip). */
export const CHART_VARS = {
  grid: "var(--color-border)",
  axis: "var(--color-border)",
  textMuted: "var(--color-text-muted)",
  text: "var(--color-text-secondary)",
  tooltipBg: "var(--color-surface-elevated)",
  tooltipBorder: "var(--color-border)",
  surface: "var(--color-surface)",
} as const;

/** Default plotting height when a caller does not constrain the container. */
export const DEFAULT_CHART_HEIGHT = 240;

export const DEFAULT_MARGIN: ChartMargin = { top: 12, right: 16, bottom: 28, left: 40 };

/** The number of categorical chart tokens declared in styles.css. */
export const CHART_SERIES_COUNT = 8;

/**
 * Resolves the categorical series color for an index to a CSS var (never a raw
 * hex). Wraps past the palette, matching the `--color-chart-1..8` ramp.
 */
export function seriesColor(index: number): string {
  return `var(--color-chart-${(index % CHART_SERIES_COUNT) + 1})`;
}

/**
 * Format a number for an axis/tooltip without external state. Trims trailing
 * zeros and uses a compact notation for large magnitudes; a caller can override
 * with its own `formatValue`.
 */
export function defaultNumberFormat(value: number): string {
  if (!Number.isFinite(value)) return "n/a";
  const abs = Math.abs(value);
  if (abs >= 1_000_000) return `${trimZeros(value / 1_000_000)}M`;
  if (abs >= 1_000) return `${trimZeros(value / 1_000)}k`;
  return trimZeros(value);
}

function trimZeros(value: number): string {
  return Number(value.toFixed(2)).toString();
}
