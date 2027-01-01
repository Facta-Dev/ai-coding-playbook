// <app> - generic premium landing sections (PLAYBOOK_FRONTEND premium landing).
// Product-agnostic building blocks borrowed from the facta_frontend
// deck/webinar pages: an eyebrow kicker, a full-bleed photo band (Backdrop +
// baked scrim + z-10 content), and a contained rounded CTA box. All copy is
// passed in; nothing here carries product content.
import type { ReactNode } from "react";
import { Backdrop } from "../ui/SmartImage";

/** Mono uppercase kicker with a leading accent dot (styles.css .section-eyebrow). */
export function Eyebrow({ children }: { readonly children: ReactNode }) {
  return <p className="section-eyebrow">{children}</p>;
}

/** Full-bleed decorative band. The Backdrop sits absolute inset-0 z-0 and bakes
 * the scrim; .photo-band-content lifts the children to z-10 so the text stays
 * above the photo (the same invariant the reference's check-landings guards). */
export function PhotoBand({ name, children }: { readonly name: string; readonly children: ReactNode }) {
  return (
    <section className="photo-band">
      <Backdrop name={name} />
      <div className="photo-band-content">{children}</div>
    </section>
  );
}

/** Contained rounded CTA box, meant to sit inside PhotoBand (styles.css
 * .section-cta). */
export function SectionCta({ children }: { readonly children: ReactNode }) {
  return <div className="section-cta">{children}</div>;
}
