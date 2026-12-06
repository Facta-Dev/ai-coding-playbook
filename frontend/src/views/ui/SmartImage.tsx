// <app> - image primitives (PLAYBOOK_FRONTEND §6.1): AVIF -> WebP sources with
// explicit dimensions (no CLS) and a brand-tinted fallback on error. Backdrop
// and CardImage are the landing-specific wrappers over the generator naming.
import { useState } from "react";

function toAvif(src: string): string {
  return src.replace(/\.webp$/, ".avif");
}

export interface SmartImageProps {
  readonly src: string;
  readonly alt: string;
  readonly width: number;
  readonly height: number;
  readonly className?: string;
  readonly loading?: "lazy" | "eager";
}

export function SmartImage({ src, alt, width, height, className, loading = "lazy" }: SmartImageProps) {
  const [errored, setErrored] = useState(false);

  if (errored) {
    return (
      <div
        className={`smart-image-fallback ${className ?? ""}`}
        style={{ aspectRatio: `${width} / ${height}` }}
        role="img"
        aria-label={alt}
      />
    );
  }

  return (
    <picture className={className}>
      <source type="image/avif" srcSet={toAvif(src)} />
      <source type="image/webp" srcSet={src} />
      <img
        src={src}
        alt={alt}
        width={width}
        height={height}
        loading={loading}
        decoding="async"
        onError={() => setErrored(true)}
      />
    </picture>
  );
}

export interface BackdropProps {
  readonly name: string;
  readonly className?: string;
}

/** Full-bleed decorative background; the band wash CSS is the fallback when the
 * generated art is missing, so no error fallback is needed here. The scrim is
 * a ::after gradient baked into the .backdrop layer (see styles.css), not a
 * positioned sibling, so the section text above stays legible without z-index
 * juggling. */
export function Backdrop({ name, className }: BackdropProps) {
  const webp = `/landing-assets/web/${name}/bg.webp`;
  const avif = `/landing-assets/web/${name}/bg.avif`;
  return (
    <div className={`backdrop ${className ?? ""}`} aria-hidden="true">
      <picture>
        <source type="image/avif" srcSet={avif} />
        <source type="image/webp" srcSet={webp} />
        <img src={webp} alt="" loading="eager" decoding="async" />
      </picture>
    </div>
  );
}

export interface CardImageProps {
  readonly page: string;
  readonly name: string;
  readonly alt: string;
  readonly className?: string;
}

/** Card art at a fixed 3:2 aspect, lazy-loaded below the fold. Card images ship
 * WebP only, so this renders a plain <img> rather than an AVIF <picture>. The
 * .card-image wrapper carries the bottom-edge dissolve and hover scale (see
 * styles.css). */
export function CardImage({ page, name, alt, className }: CardImageProps) {
  const src = `/landing-assets/images/${page}/im-${name}.webp`;
  const [errored, setErrored] = useState(false);

  if (errored) {
    return (
      <div
        className={`card-image smart-image-fallback ${className ?? ""}`}
        role="img"
        aria-label={alt}
      />
    );
  }

  return (
    <div className={`card-image ${className ?? ""}`}>
      <img
        src={src}
        alt={alt}
        width={1200}
        height={800}
        loading="lazy"
        decoding="async"
        onError={() => setErrored(true)}
      />
    </div>
  );
}
