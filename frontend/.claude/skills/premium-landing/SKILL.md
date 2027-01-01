---
name: premium-landing
description: "Compose a premium <app> landing - the section recipe, the card grid that opens the ProductSheet, and the manifest/i18n/asset wiring - as one brand-driven, accessible change."
division: client
---

# <app> Premium Landing skill

A workflow for building a premium landing page in `<app>` from the manifest,
the per-page strings and the generated assets, without hardcoding a color, a
path or product copy. The skill supplies the section recipe, the
ProductSheet-from-cards wiring and the manifest/i18n/asset contract; the agent
supplies the product copy.

## When to Activate

- A new premium landing page or section is added under `src/views/landings/`.
- A card grid needs to open the `ProductSheet` with enriched copy.
- The landing manifest, per-page i18n or asset wiring is added or changed.
- A reviewer asks whether a landing follows the premium-landing contract.

Do not activate for a logic-only change with no landing surface, or a
back-office screen that is not a marketing page.

## Core Principles

- Manifest first: `LANDING` (hero, sections, cards) and `cardBannerSrc` in
  `src/views/landings/landing-manifest.ts` are the single source of asset
  paths; components resolve through them, never hand-write a URL.
- Brand is tokens: colors, radius, motion, elevation and focus come from
  `src/styles.css` and `src/core/brand.ts`; no ad-hoc hex or spacing.
- Sections follow the recipe: `Eyebrow` -> serif headline with an accent
  italic span -> deck -> content grid -> CTA, over a `PhotoBand` whose
  `Backdrop` bakes the scrim so copy keeps contrast.
- Cards open the sheet: a card button sets the active card; the `ProductSheet`
  receives the enriched hook/value/proof copy and the 10:4 `im-modal-*` hero,
  with `description` as fallback and Close/View more/Buy semantics.
- Strings are keys: copy lives in `{page}_{lang}.json`, resolved by
  `usePageTranslation`; a literal string in a component is a REVISE.

## Rules

- Anti-hallucination: every asset path is read from the manifest and the
  generator naming contract, never invented; every color is a token, never a
  guessed hex.
- Every claim needs a source: cite `PLAYBOOK_FRONTEND.md` and the local
  implementation files for the recipe, the sheet and the asset contract.
- Do not emit the final output as a fenced code block when raw output is
  expected.
- A landing ships its manifest keys, its i18n strings and its asset references
  together; one without the others is a REVISE.
- The 3:2 card art is never CSS-cropped to the 10:4 sheet hero; generate a
  dedicated `im-modal-<key>-v1` banner.
- Decorative backgrounds are `alt=""` + `aria-hidden`; content card art gets a
  localized `alt`.

## Research References

Provenance table, every claim in a finding needs a row.

| claim | source | year | link |
| --- | --- | --- | --- |
| Landing section recipe, brand tokens, scrim | `PLAYBOOK_FRONTEND.md` section 2, 6.1 | 2026 | local file |
| ProductSheet contract (40rem, 10:4 hero, copy order) | `PLAYBOOK_FRONTEND.md` section 6.4 | 2026 | local file |
| Per-page i18n loader and fallback | `PLAYBOOK_FRONTEND.md` section 5 | 2026 | local file |
| Landing asset pipeline and `-vN` naming | `docs/landing-assets.md` | 2026 | local file |

## Output Format

A wiring sketch plus a checklist. Plain text, not a fenced block:

```
LANDING  src/views/landings/HomeLandingPage.tsx

  sections:  steps, features, lanes, faq, cta   (manifest-driven)
  cards:     ingest, classify, call, push       (open the ProductSheet)
  sheet:     10:4 im-modal-<key>-v1 hero, hook/value/proof, description fallback
  i18n:      home_en.json / home_es.json        (per-page loader)
  assets:    landing-manifest.ts + generated manifest.json

CHECKLIST
  [ ] sections follow the recipe over a scrimmed PhotoBand
  [ ] cards set the active card and open the ProductSheet
  [ ] sheet hero is the dedicated 10:4 im-modal-<key>-v1, not cropped 3:2 art
  [ ] copy reads hook -> value -> proof with a description fallback
  [ ] every string is a key, every color is a token, every path is a manifest
  [ ] decorative art alt="" aria-hidden; content art localized alt
  [ ] reduced-motion honored; focus trapped and restored
```

Summary line: `premium-landing: N section(s), M card(s) - verdict: APPROVE | REVISE`.
