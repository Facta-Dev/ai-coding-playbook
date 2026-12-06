// <app> - core: the project brand identity (PLAYBOOK_FRONTEND §2.1).
//
// One source of truth for the active project's colors and isotype contract.
// The values mirror the CSS custom properties in src/styles.css, so a
// component can fall back to these when a token is missing (e.g. a D3 chart
// reading --color-chart-* at runtime). This file imports nothing, so the SDK
// and the ViewModels can read the palette without pulling React in.

/** A CSS hex color, lowercase, six digits. */
export type ColorHex = string;

/** The isotype (pure glyph plus optional wordmark) variants the renderer supports. */
export type IsotypeVariant =
  | "mark"
  | "lockup-horizontal"
  | "lockup-stacked"
  | "mono-light"
  | "mono-dark"
  | "tinted";

/**
 * The colorblind-safe categorical ramp (Okabe-Ito): eight hues legible under
 * deuteranopia, protanopia and tritanopia. Note chart-8 (#000000) is
 * low-contrast on a dark surface; swap it for a light high-contrast value when
 * a chart renders on dark.
 */
export const OKABE_ITO: readonly ColorHex[] = [
  "#0072b2",
  "#e69f00",
  "#009e73",
  "#d55e00",
  "#cc79a7",
  "#56b4e9",
  "#f0e442",
  "#000000",
];

export interface BrandManifest {
  readonly id: string;
  readonly name: string;
  readonly colors: {
    readonly primary: ColorHex;
    /** Guaranteed AA contrast on `primary`. */
    readonly primaryForeground: ColorHex;
    readonly secondary: ColorHex;
    readonly accent: ColorHex;
    readonly deep: ColorHex;
    readonly semantic: {
      readonly success: ColorHex;
      readonly warning: ColorHex;
      readonly danger: ColorHex;
      readonly info: ColorHex;
    };
    readonly charts: { readonly palette: readonly ColorHex[] };
  };
  /** i18n key resolved from {page}_{lang}.json for the isotype's alt text. */
  readonly isotypeAltKey: string;
  readonly darkMode: "class" | "media";
}

/**
 * The default project identity: deep slate + aquamarine signal light + pyrite
 * amber accent (the landings.toml brand). primaryForeground #042f2e measures
 * ~5.8:1 on #14b8a6, clearing AA for normal text.
 */
export const brandManifest: BrandManifest = {
  id: "landing",
  name: "Heimdall",
  colors: {
    primary: "#14b8a6",
    primaryForeground: "#042f2e",
    secondary: "#2dd4bf",
    accent: "#d97706",
    deep: "#134e4a",
    semantic: {
      success: "#059669",
      warning: "#d97706",
      danger: "#dc2626",
      info: "#2563eb",
    },
    charts: { palette: OKABE_ITO },
  },
  isotypeAltKey: "brand.isotypeAlt",
  darkMode: "media",
};

/** The ordered categorical ramp for D3 series, as a fresh mutable copy. */
export function chartPalette(): string[] {
  return [...brandManifest.colors.charts.palette];
}
