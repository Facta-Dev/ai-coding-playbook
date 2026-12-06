// <app> - the public home landing (PLAYBOOK_FRONTEND §6.1).
//
// The View renders the landing manifest (hero, sections, cards) plus the brand
// isotype and per-page strings. No SDK, no ViewModel: a marketing page has no
// backend slice, so it renders content directly from the manifest + i18n. The
// hero carries an eyebrow, headline, deck, a primary/secondary CTA pair and a
// stat readout; cards render a numbered title + body over their key-art.
import { routes } from "../../core/routes";
import { usePageTranslation } from "../i18n/usePageTranslation";
import { BrandIsotype } from "../ui/BrandIsotype";
import { Backdrop, CardImage } from "../ui/SmartImage";
import { LANDING } from "./landing-manifest";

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
              <article className="landing-card" key={card.key}>
                <CardImage
                  page={LANDING.page}
                  name={card.image}
                  alt={t(`card.${card.key}.alt`)}
                />
                <span className="card-num">{String(index + 1).padStart(2, "0")}</span>
                <h3>{t(card.titleKey)}</h3>
                <p>{t(card.bodyKey)}</p>
              </article>
            ))}
          </div>
        </div>
      </section>
    </main>
  );
}
