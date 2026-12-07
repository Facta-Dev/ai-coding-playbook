---
paths:
  - "src/**"
  - "public/**"
  - "index.html"
---

# React app rules

Binding (read before editing here): `PLAYBOOK_FRONTEND.md`, `PLAYBOOK_TESTS.md`,
`PLAYBOOK_SECURITY.md` and `CLAUDE.md`.

- Stack: React 19 functional components, Vite 7, TypeScript, Motion, D3 (math
  only), plain CSS variables. Do not add a second framework, router, state
  manager, CSS system or component library.
- Layering is enforced, not conventional: View -> ViewModel -> SDK. A View
  imports its ViewModel and the UI kit, never the SDK; a ViewModel imports the
  SDK and ports, never JSX or `react-dom`; the SDK imports no React (see
  `docs/03-hexagonal-layers-and-mvvm.md`).
- Design tokens come from `src/styles.css` (`--color-*`, `--radius-*`,
  `--motion-*`, `--elev-*`, `--focus-ring`) and `src/core/brand.ts`
  (`brandManifest`, `chartPalette()`). No ad-hoc hex, spacing or motion that
  bypasses them.
- Images go through `src/views/ui/SmartImage.tsx`: AVIF -> WebP `<picture>`,
  explicit `width`/`height` (no CLS), brand-tinted fallback on error.
  Decorative art is `alt=""` + `aria-hidden`; content art gets a localized
  `alt`.
- Motion: wrap in `MotionConfig reducedMotion="user"`; `AnimatePresence` for
  mount/unmount; animate only `transform`/`opacity`.
- Charts render SVG declaratively in React; D3 supplies math only (`scale*`,
  shape generators, `ticks`) - no `d3-selection`/`d3-axis`/`d3-transition`.
  Pair a chart with a `ChartTooltip`, a `ChartEmpty` and an `sr-only`
  `ChartDataTable` (`role="img"` + `aria-label`).
- i18n: each page ships its own `{page}_{lang}.json` under
  `src/views/i18n/locales/`, resolved by `page-loader.ts` /
  `usePageTranslation.ts`. Only strings are translated.
- Gates: `make ci` (typecheck + lint + test + build), `make evals`,
  `make verify`. A failing check is fixed, never silenced.
