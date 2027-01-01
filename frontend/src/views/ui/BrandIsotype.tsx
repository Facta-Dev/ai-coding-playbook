// <app> - the project isotype (PLAYBOOK_FRONTEND §2.1): a pure eye glyph plus
// an optional wordmark, drawn in currentColor so it adapts to the surface and
// theme. Every variant shares the same SVG mark; only the wordmark presence and
// the color treatment differ.
import { brandManifest, type IsotypeVariant } from "../../core/brand";

const SIZE_PX = { sm: 16, md: 24, lg: 32 } as const;
const MIN_PX = 16;

export interface BrandIsotypeProps {
  readonly alt: string;
  readonly variant?: IsotypeVariant;
  readonly size?: "sm" | "md" | "lg" | number;
  readonly onDark?: boolean;
}

export function BrandIsotype({ alt, variant = "mark", size = "md", onDark = false }: BrandIsotypeProps) {
  const px = typeof size === "number" ? Math.max(size, MIN_PX) : SIZE_PX[size];
  const showsWordmark = variant === "lockup-horizontal" || variant === "lockup-stacked";
  const className = [
    "isotype",
    `isotype--${variant}`,
    onDark ? "isotype--on-dark" : "",
  ]
    .filter(Boolean)
    .join(" ");

  return (
    <span className={className} role="img" aria-label={alt}>
      <svg className="isotype-mark" viewBox="0 0 24 24" width={px} height={px} aria-hidden="true">
        <circle cx="12" cy="12" r="9" fill="none" stroke="currentColor" strokeWidth="2" />
        <circle cx="12" cy="12" r="3" fill="currentColor" />
      </svg>
      {showsWordmark ? <span className="isotype-wordmark">{brandManifest.name}</span> : null}
    </span>
  );
}
