---
id: UI_UX
version: 1.0.0
status: active
last_reviewed: 2026-12-27
review_cadence_days: 30
owner: design-system + frontend + accessibility
depends_on: [MASTER, FRONTEND, FRONTEND_MOBILE, DESKTOP_QT, DESKTOP_ELECTRON, CHROME_EXTENSION, URLS, SECURITY, TESTS, AUDIT]
---

# PLAYBOOK_UI_UX-codex.md — Enterprise UI/UX standard (2026) for React, React Native and desktop

<!-- Generated from PLAYBOOK_UI_UX.md by generate-playbooks-codex.py. -->

> **Codex CLI** · [Catalog](../README-codex.md) · [Shared source](../../PLAYBOOK_UI_UX.md)
>
> Use `codex-ollama` or `codex-openai`. Route `src/components/**`, `src/design-system/**`, `src/views/**` through `$recon` and record the applicable checks in `$spec-verify`.

## Parts

This playbook is split so each file stays navigable. Sections keep
their original numbers; a reference to a section not in this file lives in a
sibling part.

| Part | File | Covers |
|---|---|---|
| 1 | [`PLAYBOOK_UI_UX-codex.md`](PLAYBOOK_UI_UX-codex.md) | 1. Decisions up front (record each as an ADR) … 8. Data tables and grids (enterprise) |
| 2 | [`PLAYBOOK_UI_UX_PART2-codex.md`](PLAYBOOK_UI_UX_PART2-codex.md) | 9. Data visualization (charts, D3, maps) … Appendix H — Parity matrix template |


The UI/UX contract for every Heimdall client that has a screen: **React web**,
**React Native** (and, by contract parity, native Android/iOS), **Electron** and
**Qt** desktop, the **Chrome extension** UI and, where relevant, the **CLI/TUI**.
It defines one **design system** (tokens → primitives → components → patterns →
templates), the enterprise interaction patterns (navigation, **forms and CRUD**,
**data tables/grids**), **data visualization** (charts, D3, maps) and **BI
dashboards**, plus accessibility, internationalization, performance UX, security UX,
AI/agent UX, testing and governance.

It extends `PLAYBOOK_FRONTEND-codex.md` (MVVM + SDK, guards, shared statuses),
`PLAYBOOK_FRONTEND_MOBILE-codex.md` (device tiers, onboarding/auth flows, performance
budgets), `PLAYBOOK_DESKTOP_QT-codex.md` and `PLAYBOOK_DESKTOP_ELECTRON-codex.md` (desktop shells),
`PLAYBOOK_CHROME_EXTENSION-codex.md` (constrained UI surfaces), `PLAYBOOK_URLS-codex.md` (routes and
permission-aware UX), `PLAYBOOK_SECURITY-codex.md` (safe rendering, secrets UX),
`PLAYBOOK_TESTS-codex.md` (a11y/visual suites) and `PLAYBOOK_AUDIT-codex.md` (accessibility and
privacy evidence). Its operating model is `PLAYBOOK_MASTER-codex.md`.

The rules that carry the whole file:

1. **One token source of truth, many platform outputs.** Design decisions are data
   (W3C DTCG format) compiled to CSS variables, React Native constants, QSS/QML and
   CLI themes. No hard-coded colors, spacing, fonts or durations in components.
2. **Accessibility is a release gate, not a phase.** WCAG 2.2 AA is the floor on every
   client; charts and tables ship with accessible equivalents; keyboard parity is mandatory.
3. **Semantics before styling.** Native elements and platform controls first; ARIA/roles
   only to fill gaps, following established patterns.
4. **Server truth, honest states.** Every screen renders the shared statuses
   (`loading | ready | empty | forbidden | not-found | offline | error | policy-blocked`);
   permission-aware UI explains rather than hides.
5. **Show the data honestly.** Chart choice follows the task; axes, scales and aggregations
   are explicit; color is never the only encoding; "as of" and data-quality cues are visible.
6. **Enterprise density, human clarity.** Dense where experts work (grids, consoles),
   spacious where novices work (onboarding); density is a user setting, not a fork.
7. **Performance is UX.** Budgets for Core Web Vitals, list/grid virtualization, chart
   rendering and mobile frame time are tested in CI on the floor devices.
8. **Localization-ready from day one.** No concatenated strings, logical CSS properties,
   Intl formatting, RTL and pseudo-locale tests.
9. **Platform conventions win over pixel parity.** Same tokens and behavior, native
   idioms (iOS, Android, Windows, macOS, web).
10. **Code is the source of truth for components**; design tools carry intent and tokens,
    not the final implementation.

> Verification note (as of 2026-11-19). **WCAG 2.2** (W3C Recommendation) remains the
> practical conformance target; **WCAG 3.0** is still a working draft (latest draft September
> 2026) and is not yet a legal standard. The **European Accessibility Act** has applied since
> 28 June 2025; US ADA Title II deadlines were extended in 2026 **(verify dates)**. The W3C
> **Design Tokens (DTCG) specification 2025.10** is the first stable version. **React 19.2**
> and **React Compiler 1.0** are stable; **TanStack Table v9** is in beta (cell selection,
> keyboard navigation); TanStack Charts has progressed past pre-alpha **(verify)**; **Victory
> Native XL** requires React Native ≥ 0.79 with the New Architecture, Skia 2.x and Reanimated 4,
> and the Skia package was republished as `react-native-skia` (verify package naming at
> adoption). Items marked **(verify)** depend on versions or legal dates and must be re-checked.
> Budgets are starting points to calibrate on your own telemetry.

---

## 1. Decisions up front (record each as an ADR)

| # | Decision | Recommendation | Rationale / alternatives |
|---|---|---|---|
| D1 | Conformance | **WCAG 2.2 AA** on all clients; **EN 301 549**-aligned; keep a WCAG 3.0 watch item | Legal baselines (EAA, Section 508, ADA) reference 2.x |
| D2 | Token format | **W3C DTCG 2025.10 JSON** compiled with **Style Dictionary** (or equivalent) | Stable, vendor-neutral; supported by Figma, Tokens Studio, Penpot and others |
| D3 | Web UI | **React 19.2 + React Compiler**, TypeScript strict, headless primitives (**Radix/Base UI/React Aria**), CSS variables + CSS Modules or Tailwind v4 consuming tokens | Accessible primitives, no runtime styling cost |
| D4 | React Native UI | RN primitives + **tokens as TS constants**, a small styling layer (StyleSheet/Unistyles-class), **FlashList**, platform-adaptive components | `FRONTEND_MOBILE`; low-end budgets |
| D5 | Desktop | **Electron**: web design system + desktop conventions; **Qt**: QSS/QML generated from tokens, native styles per OS | Parity by tokens, not code |
| D6 | Tables | **TanStack Table (headless) + TanStack Virtual** as default; **AG Grid** when enterprise grid features (pivot, grouping, server-side row model, integrated charts) justify the license | Section 8 |
| D7 | Charts | **D3 modules for scales/shapes/layout** with **React owning the DOM**; **Recharts/visx/Observable Plot/AG Charts/ECharts** by use case; **Victory Native XL or Skia + d3** on React Native | Section 9 |
| D8 | Dashboards | Native dashboards on a **governed metrics layer**; embedded BI (Superset/Metabase/Grafana) only by ADR with signed tenant-scoped embedding | Section 10 |
| D9 | Forms | **react-hook-form + zod** schemas shared with the SDK/DTOs; native input types and autocomplete attributes | Section 7 |
| D10 | Server state | **TanStack Query** keyed like the API (`[userType, module, resource, tenant, params]`); URL as state for filters/sort/pagination | Shareable, restorable |
| D11 | i18n | **ICU MessageFormat** (i18next/FormatJS), `Intl` APIs, message keys shared across clients | Section 12 |
| D12 | Documentation/QA | **Storybook** per component library, interaction + a11y + visual tests; Playwright for flows | Section 17 |
| D13 | Design tool | **Figma** (variables ↔ tokens) as design reference; **Figma MCP/Dev Mode** for design-to-code; code components remain authoritative | Section 3.5 |
| D14 | Icons | One SVG icon set (single source), tree-shaken, 1.5–2 px stroke, labeled when ambiguous | Consistency and a11y |
| D15 | Motion | Tokenized durations/easings; `prefers-reduced-motion`/OS reduce-motion honored everywhere | Vestibular safety |
| D16 | Density | `comfortable` (default) and `compact` modes via tokens; per-user setting persisted | Enterprise data work |
| D17 | Theming | Light, dark, **high-contrast**, and tenant brand themes from the same token graph | White-label and accessibility |

---

## 2. Standards, regulation and platform conventions

### 2.1 Accessibility and legal baseline

| Standard/regulation | What it requires | Our position |
|---|---|---|
| **WCAG 2.2** (A/AA) | Includes 2.4.11 Focus Not Obscured (AA), 2.5.7 Dragging Movements (AA), 2.5.8 Target Size Minimum 24×24 CSS px (AA), 3.2.6 Consistent Help (A), 3.3.7 Redundant Entry (A), 3.3.8 Accessible Authentication Minimum (AA); 4.1.1 Parsing removed | **AA mandatory**; selected AAA where cheap (focus appearance, enhanced contrast for data-dense UIs) |
| **WCAG 3.0** (draft) | Outcome-based model with conformance levels still in development | Track; do not claim; design tokens and tests are structured to adapt |
| **EN 301 549 / European Accessibility Act** | Applies to many consumer-facing products/services in the EU since 28 June 2025; harmonized standard updates incorporating WCAG 2.2 expected | Treat as in scope for commerce/consumer variants (Market, Game, Avatar) and enterprise buyers' procurement |
| **US Section 508 / ADA** | Procurement and public-sector rules; Title II web rule deadlines extended **(verify)** | Maintain an **Accessibility Conformance Report (ACR/VPAT)** per client |
| **Platform a11y APIs** | iOS VoiceOver/Dynamic Type, Android TalkBack/font scale, Windows UI Automation, macOS NSAccessibility, Linux AT-SPI | Test with real assistive tech on each platform |

### 2.2 Platform design languages (how we adopt them)

| Platform | Language (verify per release) | Policy |
|---|---|---|
| iOS | Human Interface Guidelines with **Liquid Glass** (iOS 26+) | Use system components; custom translucency sparingly; honor Reduce Transparency/Increase Contrast; provide a **solid-surface compatibility mode** on Low tier (`FRONTEND_MOBILE` §3.4) |
| Android | **Material 3 / Material 3 Expressive** | Use Material components/motion tokens where native; tokens map to M3 roles; edge-to-edge and large-screen adaptive layouts |
| Windows | **Fluent 2** | Native title bar/overlay, density, keyboard shortcuts in Electron/Qt |
| macOS | AppKit conventions | Native menu bar, standard shortcuts (`Cmd`), traffic lights |
| Web | Our design system (tokens + primitives) | WAI-ARIA Authoring Practices patterns |

**Principle:** semantic roles (primary, surface, on-surface, error…) are shared; **component shapes and motion adapt to the platform**. We do not clone iOS in Android or vice versa.

### 2.3 Privacy and consumer-protection UX

Consent dialogs are **granular, with equal-prominence accept/reject**, no pre-ticked boxes, no deceptive patterns (dark-pattern review is part of design QA); permission primers precede OS prompts (`FRONTEND_MOBILE` §7.6); cookie/analytics consent follows regional law; cancellation/deletion flows are as easy as sign-up (`AUDIT` §13).

---

## 3. Design system architecture

### 3.1 Layers

```text
TOKENS (DTCG JSON)            color · type · space · radius · elevation · motion · size · z-index  (+ themes, density)
   ↓ compile (Style Dictionary)  →  CSS variables | RN TS constants | Qt QSS/QML | TUI palette | docs
PRIMITIVES                    unstyled/accessible behaviors: Dialog, Popover, Menu, Tabs, Combobox, Tooltip, Toast, Grid focus, Virtual list
COMPONENTS                    Button, Input, Select, DatePicker, Table, Card, Badge, Chart frame, EmptyState, …  (platform implementations)
PATTERNS                      Filter bar, bulk-action bar, form sections, wizard, master-detail, KPI card, drill-down, permission-gate, error panel
TEMPLATES / SHELLS            App shell (nav + top bar + tenant switcher), Admin shell, Settings, Dashboard page, List/Detail page, Wizard page
```

### 3.2 Packages and parity

```text
packages/tokens/        # DTCG JSON + build → css/ rn/ qt/ tui/ docs/
packages/ui-core/       # headless logic shared (state machines, keyboard maps, formatting) — no DOM/RN imports
packages/ui-web/        # React DOM components (web, Electron, extension UI)
packages/ui-native/     # React Native components (and generated tokens for Android/iOS native)
packages/ui-charts/     # chart frames, palettes, a11y wrappers, D3 helpers (web + native adapters)
packages/ui-patterns/   # cross-platform pattern specs (documented), web/native implementations
apps/*                  # consume the above; no one-off components in apps without DS review
```

| Platform | Implementation | Notes |
|---|---|---|
| Web/Electron/extension | `ui-web` + tokens CSS | Same components; desktop adds menus/shortcuts/window chrome |
| React Native | `ui-native` + tokens TS | Platform-adaptive (iOS/Android) components |
| Qt | QSS/QML generated from tokens + native style | Widgets-first (`DESKTOP_QT` §2.3) |
| Native Android/iOS | Tokens → Compose theme/SwiftUI assets | Same semantics, platform components (`MOBILE_*`) |
| CLI/TUI | 16/256/truecolor palette from tokens + ASCII fallback | `CLI` §5 |

**Parity matrix** (maintained in docs): for each component — web, RN, Qt, Android, iOS status (`native`, `adapted`, `n/a`), behavior notes, accessibility notes, and tests.

### 3.3 Component API conventions

* **Composition over configuration**: small components with slots; no 40-prop mega-components.
* Props: `size`, `variant`, `tone`, `state`, `disabled`, `loading`, `invalid`, `readOnly`; events `onX`; controlled/uncontrolled supported; `ref` forwarding; `data-testid` stable; no inline `style` escape hatches without review.
* Every interactive component documents: roles, keyboard map, focus behavior, states, error/empty/loading behavior, i18n (RTL, text expansion), density, theming, and test examples.
* **Breaking changes** need a codemod and a deprecation window (section 16).

### 3.4 Governance

Design-system team owns tokens/primitives/components; product teams contribute through RFCs and PRs; CODEOWNERS on `packages/tokens`, `ui-*`; every new component requires: a11y review, i18n review, responsive/density review, Storybook story with interaction + a11y tests, usage guidance, and parity plan.

### 3.5 Design tools and Codex CLI workflow

* **Figma variables ↔ DTCG tokens** (Tokens Studio or native export): designers change tokens in design; a PR updates `packages/tokens`; CI rebuilds outputs and runs contrast checks.
* **Design-to-code**: Figma MCP/Dev Mode provides structure and tokens to Codex; Codex generates components against the existing primitives, never raw one-off styles; screenshots/Playwright images verify.
* Design files reference component names and token names, not pixel values; "redlines" are generated, not hand-made.

---

## 4. Foundations (token specification)

### 4.1 Color

* **Semantic roles**, not hues: `surface`, `surface-raised`, `on-surface`, `primary`, `on-primary`, `border`, `focus`, `success|warning|danger|info` (+ `-subtle`), `data-1…data-n`, `overlay`, `disabled`.
* Authoring in a perceptual space (OKLCH) with sRGB fallbacks; automated **contrast checks** in the token build: text ≥ 4.5:1 (3:1 large), UI components and graphical objects ≥ 3:1 against adjacent colors, focus indicators ≥ 3:1.
* Themes: `light`, `dark`, `high-contrast` (forced-colors friendly), plus tenant brand overrides limited to `primary` families with contrast validation.
* Status never relies on color alone: icon + text + shape.

### 4.2 Typography

* System/variable font stack; modular scale (e.g., 12/14/16/18/20/24/32/40); line height ≥ 1.4 for body; **tabular figures** (`font-variant-numeric: tabular-nums`) for numeric columns, KPIs and tickers; monospace for IDs/code; avoid fixed pixel containers so text can resize to 200%.
* Truncation uses ellipsis with accessible full text (title/tooltip/expand), never silent clipping.

### 4.3 Spacing, layout and size

* 4-pt base with an 8-pt rhythm; layout tokens for gutters, max content width, form column widths.
* Breakpoints and **container queries** (web), **window-size classes** (Android/desktop), size classes (iOS); layouts adapt to the container, not the device.
* **Target sizes**: ≥ 24×24 CSS px minimum (WCAG 2.5.8); **recommended ≥ 44×44 pt (iOS) / 48×48 dp (Android)** for touch, with adequate spacing.
* Density tokens (`comfortable`, `compact`) scale paddings/row heights; compact never drops below accessibility minimums for targets.

### 4.4 Shape, elevation, z-index

Radius scale, elevation levels (shadow + surface tint), explicit z-index layers (`dropdown`, `sticky`, `drawer`, `modal`, `toast`) to avoid z-index wars; avoid heavy blur/shadow on low-end devices (tier-gated).

### 4.5 Motion

Duration/easing tokens (`instant`, `fast`, `base`, `slow`), motion only to explain change (not decorate); **reduced motion** removes parallax/large movements and replaces with fades; no auto-playing animation > 5 s without controls (WCAG 2.2.2).

### 4.6 Focus and interaction states

Visible focus on every interactive element, not obscured by sticky headers/footers (WCAG 2.4.11), ≥ 3:1 contrast, consistent style; states tokenized: `hover`, `pressed`, `focus-visible`, `selected`, `disabled`, `invalid`, `loading`; disabled controls remain discoverable with explanation where actions are permission-blocked.

### 4.7 Data-visualization tokens

Categorical, sequential and diverging palettes (color-blind-safe), semantic data colors (positive/negative/neutral), grid/axis/label styles, mark sizes, stroke widths, **pattern/shape tokens** for non-color encoding, and a high-contrast data palette (Appendix H).

---

## 5. Platform implementation notes

### 5.1 React web

* **React 19.2 + React Compiler 1.0** (automatic memoization; verify benefit on heavy screens and keep escape hatches for profiled hot spots), Suspense + transitions for data loading, `useOptimistic`/actions for mutations where they simplify code.
* Headless primitives (Radix/Base UI/React Aria) wrapped in our components; no direct third-party component imports in apps.
* Styling: CSS variables from tokens; logical properties (`margin-inline`, `padding-block`) for RTL; no CSS-in-JS runtime in hot paths; CSS layers to control specificity.
* Routing mirrors `PLAYBOOK_URLS`: `/app/...`, `/admin/...`, `/public/...`; per-`{userType}` shells and code splitting.
* Web specifics: skip links, landmarks, `lang`, document titles per route, focus management on route change, `prefers-color-scheme`/`forced-colors`, print styles for reports.

### 5.2 React Native

* Tokens as typed constants; adaptive components (e.g., iOS sheet vs Android bottom sheet); **FlashList** for long lists; images via expo-image with downscaling; animations with Reanimated only where measured (`FRONTEND_MOBILE` §9).
* **Accessibility props** (`accessibilityRole`, `accessibilityLabel`, `accessibilityState`, `accessibilityActions`), dynamic type/font scale up to the largest accessibility sizes, `accessibilityReduceMotion`, high contrast, touch targets ≥ 44/48.
* **Low-tier mode**: solid surfaces instead of translucency/blur, fewer shadows, no looping animation (tied to `DeviceTier`).
* Charts via Victory Native XL (Skia/Reanimated 4) or Skia + d3; tables are **lists/cards**, not DOM-like grids, except dedicated tablet/desktop layouts.

### 5.3 Electron

Web design system plus desktop conventions: native menus with accelerators, command palette, **density default compact**, multi-window state restore, drag-and-drop with keyboard alternatives, window chrome (`titleBarOverlay`) styled by tokens, no network in renderers (data via the typed bridge), GPU-off safe visuals (`DESKTOP_ELECTRON` §2.5), per-monitor DPI.

### 5.4 Qt

Widgets-first with model/view for grids/lists; **QSS and QML constants generated from tokens**; native style per OS; custom painting only for charts/specialized views with CPU fallback; accessibility via QAccessible (UIA/NSAccessibility/AT-SPI); compatibility mode with solid surfaces (`DESKTOP_QT` §2.4).

### 5.5 Chrome extension UI

Popup/side panel/options follow the web system with strict size and latency budgets; content-script UI in **Shadow DOM** with isolated CSS and explicit focus handling; no layout shift on host pages; permission and data-use explanations are first-class screens (`CHROME_EXTENSION` §10, §14).

### 5.6 CLI/TUI

Semantic palette mapped from tokens to 16/256/truecolor, high-contrast and ASCII fallbacks, no color-only meaning, accessible mode (`CLI` §4.6, §5).

---

## 6. Information architecture and navigation

* **App shell**: persistent primary navigation (left rail on desktop/tablet, bottom tabs on mobile), top bar with **tenant switcher**, global search, notifications center, help, user menu; admin shell visually distinct (`{userType}` experience), never implying authorization.
* **Command palette** (`Cmd/Ctrl+K`): navigate, search, run actions; every action reachable by menu is reachable by palette; permission-aware.
* **Deep links**: every screen has a route from the shared route table; filters/sort/pagination/tab live in the **URL** (web/extension/desktop) or navigation params (native); state is restorable and shareable.
* **Breadcrumbs** for depth ≥ 3; page titles reflect context; back behavior predictable (no trapping).
* **Permission-aware navigation**: items the user can never use are **hidden**; items blocked by state/plan are **disabled with an explanation** and an **"request access"** path showing the required permission (`requiredPermission` from the error envelope).
* **Multi-tenant clarity**: always show the active tenant; switching resets caches and announces the change; impersonation/"viewing as" shows a persistent banner and is audited.
* **Onboarding and help**: contextual help (tooltips with `aria-describedby`, inline docs), consistent help location (WCAG 3.2.6), empty states that teach, product tours skippable and re-launchable.
* **Notifications center**: unified list with categories matching push categories, read/unread, deep links, preferences.
* **Responsive patterns**: master-detail collapses to stacked navigation on narrow widths; tables convert to cards/lists; dashboards reflow by priority; desktop supports multi-pane and multi-window.

---

## 7. Forms and CRUD patterns

### 7.1 CRUD blueprint (applies to every entity)

```text
List (search · filters · sort · columns · saved views · bulk actions · export)
  → Detail (read view, related data, history/audit, permitted actions)
     → Create / Edit (form, validation, draft, conflict handling)
        → Archive / Delete (confirmation, undo window, dependency warning)
```

| Concern | Standard |
|---|---|
| **Permissions** | Controls reflect `can(permission)`; the server authorizes; blocked actions explain why |
| **Create vs edit** | Same form component; edit loads the current `version` and sends it back (optimistic locking) |
| **Conflicts (409)** | Show who/what changed, offer *reload*, *review differences*, or *overwrite* (only if permitted); never silently drop the user's edits |
| **Delete** | Prefer **archive/soft delete + undo** (toast with Undo for ~10 s); hard delete requires typed confirmation and shows dependent counts; bulk delete shows a preview list |
| **Audit** | A history tab shows who changed what and when, from the audit trail |
| **Import/export** | Wizard: upload → map columns → **dry-run validation** with downloadable error report → confirm → background job with progress; exports respect filters and permissions, large exports are async with notification |
| **Long operations** | `202` pattern: show progress/status page, allow leaving, notify on completion (`PLAYBOOK_UI_UX` §7.1) |

### 7.2 Form rules

* **Labels always visible** (no placeholder-as-label); helper text for constraints; required indicated textually, not by color alone; group related fields with `fieldset/legend`.
* **Native input types** and `autocomplete` tokens (`email`, `username`, `new-password`, `one-time-code`, `street-address`…); don't block paste; password managers supported; accessible authentication (no cognitive tests) (WCAG 3.3.8).
* **Validation timing**: validate on blur and on submit, revalidate on change after the first error; **inline error text linked via `aria-describedby`**, `aria-invalid`, an **error summary** at the top on submit with links to fields, focus moved to the summary; server validation errors map to fields from the error envelope.
* **Never clear user input on error**; preserve drafts; **unsaved-changes guard** on navigation; optional autosave for long forms with explicit status ("Saved 12:03").
* **Redundant entry** avoided (WCAG 3.3.7): prefill known data, remember choices within a flow.
* **Wizards/steppers** only for genuinely sequential tasks; show progress, allow back, persist partial state; keep steps ≤ ~7; summary/review step before commit.
* **Async selects/comboboxes** for relationships: debounced search, keyboard operable, show recent/selected, virtualized results, announce result counts.
* **Dates/times/money**: locale-aware pickers with typed input fallback; time zone explicit for scheduled items; `Intl.NumberFormat` for currency/units; no masks that fight IME/paste.
* **Rich text/files**: sanitize rich text on input and render; upload with progress, size/type limits, virus-scan status, retry/cancel; drag-and-drop always paired with a button (WCAG 2.5.7).
* **Field-level permissions**: read-only fields look read-only (not disabled gray) and remain readable by assistive tech.
* **Destructive/irreversible actions** use specific verbs ("Delete 12 leads") and show consequences; confirmation dialogs trap focus and return it on close.
* **Mobile**: one-column forms, appropriate keyboards (`inputMode`/`keyboardType`), keyboard avoidance, sticky primary action not obscuring fields.

### 7.3 State and feedback

Every screen implements the shared statuses with consistent components (`Skeleton`, `EmptyState`, `ErrorPanel` with correlation ID and retry, `ForbiddenPanel` with `requiredPermission`, `OfflineBanner`, `PolicyBlockedPanel`); toasts for non-critical confirmations (never the only place errors appear); inline messages for field/section errors; blocking banners for system-level issues.

---

## 8. Data tables and grids (enterprise)

### 8.1 Choosing the grid

| Need | Choice |
|---|---|
| Standard lists/tables (sort, filter, paginate, select, row actions), full design control | **TanStack Table (headless) + TanStack Virtual** inside our `Table` component |
| Pivoting, grouping/aggregation, tree data, range selection, server-side row model, integrated charts | **AG Grid** (assess license and bundle cost; wrap behind our `DataGrid` API) |
| Simple read-only tables < ~200 rows | Semantic `<table>` with minimal JS |
| Large time series/telemetry tables | Virtualized + server-side windowing; consider canvas-based grids by ADR |
| Mobile | **FlashList** + card rows (no desktop grids) |
| Qt | Model/view (`QTableView`/`QTreeView`) with custom delegates |

Wrap whichever engine behind **our API** so applications never import it directly; TanStack Table v9 (reactive core, cell selection, keyboard navigation) is evaluated when stable **(verify)**.

### 8.2 Required capabilities

| Capability | Standard |
|---|---|
| **Semantics** | Real `<table>/<th scope>` for simple tables; **ARIA `grid`** only when cells are interactive; `aria-sort`, `aria-rowcount/colcount`, `aria-rowindex` with virtualization; caption/label |
| **Keyboard** | Tab enters the grid once; arrow keys move cell focus (roving tabindex); `Home/End`, `Ctrl+Home/End`, `PageUp/PageDown`; `Enter` activates/edit; `Esc` cancels edit; `Space` toggles selection; documented in Appendix C |
| **Sorting/filtering** | Header controls with visible sort state; multi-sort by modifier; column filters and a global search; filter chips summarize active filters with "clear all"; state in the URL |
| **Columns** | Resize, reorder, pin (start/end), show/hide, sensible defaults per role; **saved views** (named, shareable, per-user and per-tenant defaults) |
| **Selection** | Checkbox column, shift-click range, select-all (page vs all-matching with explicit count), persistent selection across pages, **bulk action bar** with counts and permission-aware actions |
| **Editing** | Inline edit for simple fields with validation and undo; complex edits open a drawer/form; optimistic updates with rollback and conflict handling |
| **Pagination** | **Cursor-based**, with total count when affordable; infinite scroll only with "load more" fallback and preserved scroll position; page size selector within backend caps |
| **Virtualization** | Always above ~100–200 rows; stable row heights where possible; keep focus and selection when rows recycle |
| **Layout** | Sticky header/first column, horizontal scroll with visible scrollbar affordance, **numbers right-aligned with tabular figures**, units in headers, truncation with tooltip/expand, responsive collapse to cards |
| **Row actions** | Primary action = row click (open detail); secondary actions in a kebab menu with labels; destructive actions confirmed |
| **Grouping/aggregation/tree** | Expand/collapse with `aria-expanded`; group counts/aggregates; totals row clearly distinguished |
| **Export** | CSV/XLSX honoring filters, columns and permissions; async for large sets with notification; never export hidden/forbidden columns |
| **Empty/loading/error** | Skeleton rows keep layout; empty states distinguish "no data yet" vs "no results for filters" (offer clear filters) |
| **Live updates** | Realtime row updates via the shared realtime contract, coalesced; a "N new rows" affordance instead of jumping content; announce updates politely (`aria-live="polite"`) with rate limits |
| **Row-level security** | Server enforces; UI never relies on client-side filtering for confidentiality |

### 8.3 Performance budgets

| Scenario | Budget |
|---|---|
| Initial render of a virtualized grid (50 visible rows) | ≤ 100 ms after data arrival |
| Scroll through 10,000 client-side rows | Sustained 60 fps on Typical hardware; no long tasks > 50 ms |
| 100,000+ rows | Server-side model (sorting/filtering/aggregation on the server) |
| Column resize/reorder | No full-grid re-render; ≤ 16 ms per frame |
| Selection of N rows | Constant-time toggles; bulk actions operate on IDs or filter definitions, not row objects |

---

---

> Continues in [`PLAYBOOK_UI_UX_PART2-codex.md`](PLAYBOOK_UI_UX_PART2-codex.md).
