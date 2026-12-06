// <app> - per-page translation loader tests (PLAYBOOK_FRONTEND §5.1.3).
// Verifies exact resolution and the default-language fallback.
import { describe, expect, it } from "vitest";
import { loadPageTranslations, supportedLanguages } from "../../../src/views/i18n/page-loader";

describe("page-loader", () => {
  it("loads the English dictionary for a known page", () => {
    expect(loadPageTranslations("leads-list", "en")["pageTitle"]).toBe("Leads");
  });

  it("loads the Spanish dictionary for a known page", () => {
    expect(loadPageTranslations("leads-list", "es")["pageTitle"]).toBe("Prospectos");
  });

  it("falls back to the default language for a missing language", () => {
    expect(loadPageTranslations("leads-list", "fr")["pageTitle"]).toBe("Leads");
  });

  it("returns an empty dictionary for an unknown page", () => {
    expect(loadPageTranslations("does-not-exist", "en")).toEqual({});
  });

  it("reports the supported language codes", () => {
    const langs = supportedLanguages();
    expect(langs).toContain("en");
    expect(langs).toContain("es");
  });
});
