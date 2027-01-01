// <app> - the public home landing (PLAYBOOK_FRONTEND §6.1).
//
// The View renders the landing manifest (hero, sections, cards) plus the brand
// isotype and per-page strings. No SDK, no ViewModel: a marketing page has no
// backend slice, so it renders content directly from the manifest + i18n. The
// hero carries an eyebrow, headline, deck, a primary/secondary CTA pair and a
// stat readout; cards render a numbered title + body over their key-art and
// open the product sheet on click. A premium closing band (PhotoBand +
// SectionCta + Eyebrow) sits below the cards.
import { useState } from "react";
import { routes } from "../../core/routes";
import { usePageTranslation } from "../i18n/usePageTranslation";
import { BrandIsotype } from "../ui/BrandIsotype";
import { Backdrop, CardImage } from "../ui/SmartImage";
import { ProductSheet } from "../ui/ProductSheet";
import { Eyebrow, PhotoBand, SectionCta } from "./LandingSections";
import { LANDING, cardBannerSrc, type LandingCard } from "./landing-manifest";

/** The hero stat readout: a value plus an i18n label key. */
interface ReadoutCell {
  readonly value: string;
  readonly labelKey: string;
}

const READOUT: readonly ReadoutCell[] = [
  { value: "4", labelKey: "hero.stat.1" },
  { value: "MVVM", labelKey: "hero.stat.2" },
  { value: "D3", labelKey: "hero.stat.3" },
  { value: "Motion", labelKey: "hero.stat.4" },
];

export function HomeLandingPage() {
  const { t } = usePageTranslation("home");
  const [activeCard, setActiveCard] = useState<LandingCard | null>(null);

  const closeSheet = () => setActiveCard(null);

  return (
    <main className="landing">
      <header className="landing-hero">
        <Backdrop name={LANDING.hero} />
        <div className="container hero-inner">
          <BrandIsotype alt={t("brand.isotypeAlt")} variant="mark" size="lg" />
          <span className="eyebrow">{t("hero.eyebrow")}</span>
          <h1>{t("hero.title")}</h1>
          <p className="deck">{t("hero.deck")}</p>
          <div className="hero-cta">
            <a className="btn btn-primary" href={routes.auth.login()}>
              {t("hero.cta")} <span aria-hidden="true">&rarr;</span>
            </a>
            <a className="btn btn-ghost" href="#cards">
              {t("hero.ctaSecondary")} <span aria-hidden="true">&darr;</span>
            </a>
          </div>
          <div className="hero-readout">
            {READOUT.map((cell) => (
              <div className="readout-cell" key={cell.labelKey}>
                <span className="readout-value">{cell.value}</span>
                <span className="readout-label">{t(cell.labelKey)}</span>
              </div>
            ))}
          </div>
        </div>
      </header>

      {LANDING.sections.map((section) => (
        <section key={section.key} className="landing-section">
          <Backdrop name={section.band} />
          <div className="container">
            <h2>{t(`section.${section.key}.title`)}</h2>
            <p>{t(`section.${section.key}.body`)}</p>
          </div>
        </section>
      ))}

      <section id="cards" className="landing-cards">
        <div className="container">
          <div className="card-grid">
            {LANDING.cards.map((card, index) => (
              <button
                type="button"
                className="landing-card"
                key={card.key}
                onClick={() => setActiveCard(card)}
              >
                <CardImage page={LANDING.page} name={card.image} alt={t(`card.${card.key}.alt`)} />
                <span className="card-num">{String(index + 1).padStart(2, "0")}</span>
                <span className="landing-card-title" role="heading" aria-level={3}>
                  {t(card.titleKey)}
                </span>
                <span className="landing-card-body">{t(card.bodyKey)}</span>
              </button>
            ))}
          </div>
        </div>
      </section>

      <PhotoBand name="landing-cta-v1">
        <SectionCta>
          <Eyebrow>{t("closing.eyebrow")}</Eyebrow>
          <h2>{t("closing.title")}</h2>
          <p>{t("closing.body")}</p>
          <a className="btn btn-primary" href={routes.auth.login()}>
            {t("closing.action")}
          </a>
        </SectionCta>
      </PhotoBand>

      <ProductSheet
        isOpen={activeCard !== null}
        onClose={closeSheet}
        labels={{
          close: t("sheet.close"),
          viewMore: activeCard ? t(`modal.${activeCard.key}.hrefLabel`) : "",
          buy: t("sheet.buy"),
        }}
        {...(activeCard
          ? {
              image: cardBannerSrc(LANDING.page, activeCard),
              title: t(activeCard.titleKey),
              hook: t(`modal.${activeCard.key}.hook`),
              value: t(`modal.${activeCard.key}.value`),
              proof: t(`modal.${activeCard.key}.proof`),
              description: t(activeCard.bodyKey),
              ...(activeCard.href ? { href: activeCard.href } : {}),
            }
          : {})}
      />
    </main>
  );
}
