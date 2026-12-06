// <app> - landing manifest data-contract tests: the banner fallback resolves a
// dedicated modal hero over the card art, and every card declares its modal
// copy block in both languages (the kit's single source of truth split).
import { describe, expect, it } from "vitest";
import { LANDING, cardBannerSrc, type LandingCard } from "../../../src/views/landings/landing-manifest";
import homeEn from "../../../src/views/i18n/locales/home_en.json";
import homeEs from "../../../src/views/i18n/locales/home_es.json";

function makeCard(overrides: Partial<LandingCard> = {}): LandingCard {
  return {
    key: "ingest",
    image: "ingest-v1",
    titleKey: "card.ingest.title",
    bodyKey: "card.ingest.body",
    ...overrides,
  };
}

describe("landing manifest", () => {
  it("falls back to the card image when no modalImage is set", () => {
    expect(cardBannerSrc("landing", makeCard())).toBe(
      "/landing-assets/images/landing/im-ingest-v1.webp",
    );
  });

  it("prefers the dedicated modal hero when modalImage is set", () => {
    expect(cardBannerSrc("landing", makeCard({ modalImage: "modal-ingest-v1" }))).toBe(
      "/landing-assets/images/landing/im-modal-ingest-v1.webp",
    );
  });

  it("declares the modal copy block for every card in both languages", () => {
    const fields = ["hook", "value", "proof", "hrefLabel"] as const;
    for (const card of LANDING.cards) {
      for (const dict of [homeEn, homeEs] as const) {
        for (const field of fields) {
          const key = `modal.${card.key}.${field}`;
          expect((dict as Record<string, string>)[key], `${key} is missing`).toBeTruthy();
        }
      }
    }
  });
});
