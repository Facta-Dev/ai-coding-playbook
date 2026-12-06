// <app> - the React hook that resolves a page's strings (PLAYBOOK_FRONTEND §5.1.4).
//
// A View calls usePageTranslation(page) and receives t(key); the dictionary is
// loaded once per (page, lang) and a missing key renders as itself rather than
// throwing, so a partially-complete translation never crashes a page.
import { useCallback, useMemo } from "react";
import { loadPageTranslations, type TranslationDict } from "./page-loader";

export interface PageTranslation {
  readonly t: (key: string) => string;
  readonly lang: string;
}

export function usePageTranslation(page: string, lang = "en"): PageTranslation {
  const dict: TranslationDict = useMemo(() => loadPageTranslations(page, lang), [page, lang]);
  const t = useCallback((key: string) => dict[key] ?? key, [dict]);
  return { t, lang };
}
