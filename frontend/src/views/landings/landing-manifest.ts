// <app> - the landing page manifest (PLAYBOOK_FRONTEND §6.1 + the generator
// naming contract). Every image path is derived from the generator's output
// here, so the UI never concatenates an asset URL by hand:
//   backgrounds -> web/<band>/bg.{avif,webp}
//   cards       -> images/<page>/im-<name>.webp
// This mirrors the landings.toml [pages.landing] section and card set.
export interface LandingSection {
  readonly key: string;
  readonly band: string;
}

export interface LandingCard {
  readonly key: string;
  readonly image: string;
  /** i18n key for the card title (e.g. "card.ingest.title"). */
  readonly titleKey: string;
  /** i18n key for the card body (e.g. "card.ingest.body"). */
  readonly bodyKey: string;
  /** Optional dedicated 10:4 sheet banner art; falls back to `image`. */
  readonly modalImage?: string;
  /** Optional "View more" redirect shown in the sheet; omitted hides the button. */
  readonly href?: string;
}

/** Resolves the sheet banner asset path for a card: a dedicated modal hero when
 * present, otherwise the card art (same generator naming CardImage uses). */
export function cardBannerSrc(page: string, card: LandingCard): string {
  return `/landing-assets/images/${page}/im-${card.modalImage ?? card.image}.webp`;
}

export interface LandingManifest {
  readonly page: string;
  readonly hero: string;
  readonly sections: readonly LandingSection[];
  readonly cards: readonly LandingCard[];
}

export const LANDING: LandingManifest = {
  page: "landing",
  hero: "landing-v1",
  sections: [
    { key: "steps", band: "landing-steps-v1" },
    { key: "features", band: "landing-features-v1" },
    { key: "lanes", band: "landing-lanes-v1" },
    { key: "faq", band: "landing-faq-v1" },
    { key: "cta", band: "landing-cta-v1" },
  ],
  cards: [
    { key: "ingest", image: "ingest-v1", titleKey: "card.ingest.title", bodyKey: "card.ingest.body" },
    { key: "classify", image: "classify-v1", titleKey: "card.classify.title", bodyKey: "card.classify.body" },
    { key: "call", image: "call-v1", titleKey: "card.call.title", bodyKey: "card.call.body" },
    { key: "push", image: "push-v1", titleKey: "card.push.title", bodyKey: "card.push.body" },
  ],
};
