# ADR 0004 - Flat src layout and a lazy stack (no Tailwind / TanStack / i18next / Zod)

- Status: accepted
- Date: 2026-12-06
- Deciders: frontend kit integrator

## Context

PLAYBOOK_FRONTEND.md v2 (the normative contract) prescribes a multi-client
monorepo (`apps/web` + `packages/{sdk,core,viewmodels,brand,tokens,ui-web}`),
per-page i18n via `{page}_{lang}.json`, D3.js and Motion as first-class
capabilities, and recommends TanStack Router/Query/Table, Zod, Base UI and
i18next. This kit is a single flat Vite SPA that previously shipped only the
leads-list slice.

Two questions had to be settled before adding the mandated capabilities:

1. Monorepo (`apps/` + `packages/`) or flat `src/`?
2. Which of the "recommended" libraries are mandatory now, versus deferred?

## Decision

1. **Flat `src/` layout.** Keep `src/{core,sdk,viewmodels,views}` and add the
   domains (`landings`, `auth`, `user`, `admin`) plus the shared UI
   (`views/ui`, `views/i18n`) as sibling folders. The playbook's `packages/`
   split exists to share code across web + native + extension, which this kit
   explicitly does not ship (README "What is not included"). A monorepo would
   break `scripts/verify-template.sh`, which `tar`s the flat tree.

2. **D3.js and Motion only.** Add `d3` (+ `@types/d3`) and `motion` (the two
   capabilities PLAYBOOK_FRONTEND v2 marks *mandatory*, rule 8). Defer the
   *recommended* set (Tailwind, TanStack Router/Query/Table, i18next, Zod, Base
   UI) and document the upgrade path below.

3. **Dependency-free router and i18n.** A ~30-line history + popstate router
   (`src/views/router.tsx`) replaces TanStack Router; a static-import per-page
   i18n loader (`src/views/i18n/page-loader.ts`) replaces i18next. Both keep
   the gates library-light and the node `renderToString` test environment
   intact.

## Upgrade path (when the need is real)

| Today | Replace with | Trigger |
|---|---|---|
| `src/views/router.tsx` | `@tanstack/react-router` | nested routes, typed search params, loaders/guards |
| `src/views/i18n/page-loader.ts` | `i18next` + the dedicated `page-loader` | pluralization, interpolation, lazy/remote locale loading |
| hand-written `Lead`/`Stage` types | `zod` + OpenAPI-generated DTOs | a real backend contract |
| plain CSS (`styles.css`) | Tailwind (tokens as CSS vars) | a design system with utility composition |
| `AnimatedModal` (Motion + focus hook) | Base UI / Radix Dialog | more than one modal pattern |

D3.js and Motion stay: they are the mandatory visualization/animation
capabilities, not recommendations.

## Consequences

- `make ci` gains no new heavyweight toolchain beyond `d3` + `motion`.
- New pages add a locale file and a registry entry, not an i18next config.
- The upgrade path is one-line-per-row, so the deferral is cheap to reverse.
