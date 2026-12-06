// <app> - per-page translation loader (PLAYBOOK_FRONTEND §5).
//
// Each page has its own {page}_{lang}.json (e.g. leads-list_en.json). The
// locales are statically imported (not import.meta.glob, whose eager JSON mode
// splits dotted keys into a nested namespace) so resolution is a plain object
// lookup, synchronous, and works in the node renderToString test environment.
// A missing language falls back to the default language, then to an empty dict
// (keys render as themselves).
import adminOverview_en from "./locales/admin-overview_en.json";
import adminOverview_es from "./locales/admin-overview_es.json";
import home_en from "./locales/home_en.json";
import home_es from "./locales/home_es.json";
import leadsList_en from "./locales/leads-list_en.json";
import leadsList_es from "./locales/leads-list_es.json";
import login_en from "./locales/login_en.json";
import login_es from "./locales/login_es.json";

export type TranslationDict = Record<string, string>;

const DEFAULT_LANG = "en";

const REGISTRY: Record<string, TranslationDict> = {
  home_en,
  home_es,
  login_en,
  login_es,
  "leads-list_en": leadsList_en,
  "leads-list_es": leadsList_es,
  "admin-overview_en": adminOverview_en,
  "admin-overview_es": adminOverview_es,
};

/** Resolves the dictionary for a page and language, with a controlled fallback. */
export function loadPageTranslations(page: string, lang: string): TranslationDict {
  const exact = REGISTRY[`${page}_${lang}`];
  if (exact) return exact;
  if (lang !== DEFAULT_LANG) {
    const fallback = REGISTRY[`${page}_${DEFAULT_LANG}`];
    if (fallback) return fallback;
  }
  return {};
}

/** The distinct language codes present in the locale set. */
export function supportedLanguages(): string[] {
  const langs = new Set<string>();
  for (const key of Object.keys(REGISTRY)) {
    const code = key.split("_")[1];
    if (code) langs.add(code);
  }
  return [...langs].sort();
}
