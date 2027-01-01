---
id: UI_UX_PART2
version: 1.0.0
status: active
last_reviewed: 2026-12-27
review_cadence_days: 30
owner: design-system + frontend + accessibility
depends_on: [UI_UX]
---

# PLAYBOOK_UI_UX_PART2-codex.md — PLAYBOOK_UI_UX-codex.md — Enterprise UI/UX standard (2026) for React, React Native and desktop (part 2)

<!-- Generated from PLAYBOOK_UI_UX_PART2.md by generate-playbooks-codex.py. -->

> **Codex CLI** · [Catalog](../README-codex.md) · [Shared source](../../PLAYBOOK_UI_UX_PART2.md)
>
> Use `codex-ollama` or `codex-openai`. Route `src/components/**`, `src/design-system/**`, `src/views/**` through `$recon` and record the applicable checks in `$spec-verify`.

> Part 2 of 2. Main entry: [`PLAYBOOK_UI_UX-codex.md`](PLAYBOOK_UI_UX-codex.md). Covers: 9. Data visualization (charts, D3, maps) … Appendix H — Parity matrix template.

## 9. Data visualization (charts, D3, maps)

### 9.1 Principles

1. **Start from the question**, then pick the chart: comparison, ranking, trend, distribution, composition, relationship, geographic, flow, hierarchy (matrix below).
2. **Honest encoding**: bars start at zero; consistent scales across small multiples; no dual axes unless unavoidable and clearly labeled; avoid 3D and decorative effects; limit pies/donuts to ≤ 5 parts.
3. **Direct labeling and annotations** beat legends; highlight what matters (thresholds, targets, events); show **uncertainty/confidence** when data is estimated.
4. **Context**: units, time range, "as of" timestamp, data source/definition link, comparison baseline.
5. **Color is a secondary channel**: add shape, pattern, position, labels; palettes are color-blind-safe and contrast-checked.
6. **Interaction serves the task**: tooltips, crosshair, brush/zoom, legend toggles, cross-filtering, drill-down, all keyboard-operable.
7. **Progressive disclosure** of density: overview first, details on demand.

### 9.2 Chart selection matrix

| Task | Prefer | Avoid |
|---|---|---|
| Compare categories | Horizontal/vertical bar, dot plot | Pie with many slices |
| Rank | Sorted bar/lollipop | Unsorted bars |
| Trend over time | Line, area (single series), sparkline | Stacked areas with many series |
| Distribution | Histogram, box/violin, ECDF, density | Averages only |
| Composition | Stacked bar (few series), treemap, waffle | Donut with many parts |
| Relationship | Scatter, bubble (size = 3rd variable), heatmap/matrix | Dual-axis lines |
| Part-to-whole over time | 100% stacked bars, small multiples | 3D stacked |
| Flow/conversion | Funnel (with absolute counts), Sankey (few nodes) | Decorative flows |
| Geography | Choropleth (normalized), symbol map, hexbin | Raw counts on choropleth |
| Hierarchy/network | Treemap, sunburst (sparingly), force/node-link with limits | Hairballs |
| KPI | Number + delta + sparkline + target | Gauge dials |
| Real-time | Streaming line with freeze/pause, rolling window | Autoscaling axes that jitter |

### 9.3 Library selection

| Need | Library | Notes |
|---|---|---|
| Bespoke/custom visualizations | **D3 (scale, shape, axis helpers, array, time, format, geo, hierarchy, force, contour, zoom, brush)** | **React owns the DOM**; use D3 for math/layout, not for DOM mutation, to avoid conflicts with React |
| Concise exploratory/analytic charts | **Observable Plot** | Layered grammar; good defaults; SVG |
| Standard dashboard charts in React | **Recharts**, **visx** (primitives), **Nivo** | SVG; best below ~10k points |
| Large data and many chart types | **Apache ECharts**, **AG Charts** (canvas; large datasets; built-in accessibility features) | Progressive rendering and sampling |
| Declarative specs / portability | **Vega-Lite** | Good for server-defined charts and exports |
| Geospatial layers | **deck.gl**, MapLibre | WebGL for dense layers |
| Very high-frequency time series | **uPlot** or canvas/WebGL components | Minimal overhead |
| Composable D3-interoperable grammar | **TanStack Charts** (past pre-alpha; verify stability) | Evaluate behind our chart frame |
| React Native | **Victory Native XL** (Skia + Reanimated 4, RN ≥ 0.79 New Arch) or **Skia + d3-scale/d3-shape**; `react-native-gifted-charts` for simple needs | Respect Low-tier rules; no WebView charts on Low |
| Qt | **Qt Graphs/Qt Charts** (check license per module) or custom painting | CPU fallback; QAccessible descriptions |
| Native Android/iOS | Compose canvas/Vico-class libs; Swift Charts | Same tokens and a11y rules |

All charts are wrapped in our **`ChartFrame`** (title, subtitle, units, "as of", legend, actions, loading/empty/error states, a11y wrapper) so libraries stay swappable.

### 9.4 Rendering strategy by data volume

| Points per series/view | Strategy |
|---|---|
| ≤ ~2,000 | SVG with full interactivity |
| ~2,000–50,000 | Canvas; **downsample** (LTTB or min/max per pixel column) to the pixel width; keep full data for tooltips by nearest-point lookup |
| 50,000–1M+ | Server-side aggregation/tiling; canvas/WebGL; progressive rendering; web workers; never ship raw data to the client |
| Streaming | Ring buffer + incremental draw; cap update rate (≤ 1–2 Hz visually for KPIs, ≤ 30 Hz for live charts); pause/freeze control |

Always aggregate on the server when the grain exceeds what the screen can show; show the **applied aggregation** ("daily average").

### 9.5 Accessibility for charts

* A chart is a **figure**: `role="img"` (or `figure`) with an accessible name and a **short summary of the insight** ("Revenue rose 12% in Q3, led by EMEA"), plus a **"View as table"** toggle exposing the underlying data in an accessible table (also the printable/exportable alternative).
* **Keyboard**: focusable chart region, arrow keys move between data points/series with announced values, `Esc` leaves, legend items are toggle buttons with `aria-pressed`.
* **Contrast**: marks and lines ≥ 3:1 against background; gridlines subtle but visible; text labels ≥ 4.5:1; don't rely on color: use patterns/markers/direct labels.
* **High-contrast and forced-colors** modes supported; **reduced motion** disables animated transitions.
* **Text alternatives for dashboards**: each widget has a title and summary; screen-reader users can skip widgets via headings/landmarks.
* Optional **sonification** for time series is a progressive enhancement, never the only alternative.

### 9.6 Time, numbers, locale

Time zones explicit (store UTC, display in user/tenant zone, show the zone), DST-safe axes, gaps visible (no interpolation across missing data unless declared), `Intl.DateTimeFormat/NumberFormat` (compact notation, units), locale-aware decimal/thousand separators, RTL axis mirroring, fiscal calendars as explicit options.

### 9.7 D3-in-React pattern (sketch)

```tsx
export function LineChart({ data, width, height, label, summary }: LineChartProps) {
  const m = { top: 16, right: 16, bottom: 28, left: 44 };
  const x = useMemo(() => d3.scaleUtc().domain(d3.extent(data, d => d.t) as [Date, Date]).range([m.left, width - m.right]), [data, width]);
  const y = useMemo(() => d3.scaleLinear().domain([0, d3.max(data, d => d.v) ?? 0]).nice().range([height - m.bottom, m.top]), [data, height]);
  const d = useMemo(() => d3.line<Point>().x(p => x(p.t)).y(p => y(p.v)).defined(p => p.v != null)(data) ?? '', [data, x, y]);
  return (
    <figure>
      <svg role="img" aria-label={`${label}. ${summary}`} viewBox={`0 0 ${width} ${height}`}>
        <Axis scale={y} orientation="left" />          {/* React-rendered axes from d3 ticks */}
        <Axis scale={x} orientation="bottom" />
        <path d={d} fill="none" stroke="var(--data-1)" strokeWidth={2} />
      </svg>
      <ViewAsTable data={data} caption={label} />      {/* accessible equivalent */}
    </figure>
  );
}
```

---

## 10. BI dashboards and analytics UX

### 10.1 Dashboard types and layout

| Type | Purpose | Layout |
|---|---|---|
| **Operational** | Monitor now (queues, runs, errors, campaigns) | Real-time KPIs, status tiles, alerts, short time windows |
| **Analytical** | Explore and explain (funnels, cohorts, segments) | Filters + linked charts + detail table, drill-down |
| **Strategic/executive** | Outcomes over longer periods | Few KPIs with targets and trends, annotations |

Layout rules: **inverted pyramid** (most important top-left), a KPI row (value, delta vs comparison, sparkline, target), trend and breakdown charts in the middle, **detail table** at the bottom; 5–9 widgets per view; consistent grid; reflow by priority on small screens; each widget has title, units, "as of", info/definition popover, and actions (export, expand, share).

### 10.2 Filters, drill-down and state

* **Global filters** (time range, tenant/team/segment) at the top and **local filters** per widget; the active filter summary is always visible; comparison period (previous period/year) is one control.
* **Cross-filtering** (click a bar to filter others) with clear reset; **drill-down** (hierarchy), **drill-through** (to detail records) honoring permissions; breadcrumbs for drill paths.
* **State in the URL** (filters, range, selected widget, sort) so views are shareable and restorable; **saved views** per user/team with defaults per role.
* **Time range picker**: presets + custom, relative vs absolute, time zone shown, validation of large ranges against query budgets.

### 10.3 Data trust and freshness

* Show **freshness** ("Updated 2 min ago", stale warning), **data quality** flags (incomplete day, late-arriving data), **definition** links for each metric.
* **One governed semantic layer** (metrics defined once: name, formula, grain, owner) serves every client; dashboards never recompute business metrics ad hoc; metric changes are versioned and annotated on charts.
* **Loading** is per widget (skeletons), never blocking the page; failures isolate to the widget with retry; partial results are labeled.

### 10.4 Performance and architecture

* Query budgets per widget (e.g., p95 ≤ 2–3 s); server-side aggregation and caching; progressive widget loading by visibility; debounce filter changes; cancel in-flight queries on change; materialized aggregates for common grains.
* Realtime widgets use the shared realtime contract (`BACKEND` §7, `DESKTOP_QT` §8) with snapshot + stream and visual update caps; pause/freeze for analysis.
* Large exports and scheduled reports run as background jobs (PDF/CSV/XLSX), rendered server-side with the same tokens (headless rendering) and delivered via notification/email with signed links.

### 10.4.1 Embedded BI (when you don't build)

Embedding Superset/Metabase/Grafana is acceptable by ADR when time-to-value dominates: use **signed, short-lived, tenant-scoped embed tokens**, strict CSP/frame-ancestors, row-level security enforced in the BI tool *and* the warehouse, theming via tokens where supported, no secrets in the browser, and an accessibility review (embedded tools often fall short of WCAG).

### 10.5 Alerts, annotations, sharing

Threshold and anomaly **alerts** (email/push/in-app) with owner and runbook link; **annotations** on charts (deploys, campaigns, incidents); sharing with permission checks (view-only links honor RLS), **scheduled reports**, snapshots with timestamp and filter definition.

### 10.6 Mobile and desktop dashboards

* **Mobile (RN/native)**: prioritized KPI cards, swipeable detail, simplified charts, offline cache with "as of", widgets/glanceable surfaces, no dense grids; push for alerts.
* **Desktop**: multi-pane/multi-monitor, compact density, keyboard shortcuts, kiosk/TV mode (large type, auto-refresh, no hover-only info).

### 10.7 Self-service builders

If users can build charts/dashboards: guardrails (allowed dimensions/measures from the semantic layer, chart-type recommendations from the selection matrix), permission-aware data, preview with row limits, versioning and ownership, **no raw SQL** for non-analysts, query-cost warnings.

### 10.8 AI-assisted analytics UX

Natural-language questions return **chart + table + the metric definition and filters used**; show the **generated query/plan** on demand; label AI output, show uncertainty, allow correction; actions suggested by AI that change data require human approval with a plan preview (`MCP_CODE_MODE_RUST` §6.3).

---

## 11. Feedback, status and agent/AI UX

| Pattern | Standard |
|---|---|
| **System status** | Global banner for incidents/maintenance with link to status page; per-feature degraded notices |
| **Loading** | Skeletons for known layouts, spinners only for short indeterminate waits (< ~1 s), progress with ETA for long tasks |
| **Optimistic UI** | Only for idempotent, easily reversible actions; rollback with explanation |
| **Errors** | Human message + next step + correlation ID (copy); never raw stack traces; map error taxonomy to UI states (`PLAYBOOK_UI_UX` §7.3) |
| **Permission denied** | Explain what's missing (`requiredPermission`), who can grant, offer "request access" |
| **Session timeout/step-up** | Warn before expiry with option to extend; preserve work; step-up auth modal returns the user to the same state |
| **Offline** | Clear offline banner, queued actions indicator, conflict resolution on reconnect |
| **Agent/AI interactions** | Stream responses; show **what the agent is doing** (tools/steps) in a collapsible activity log; **plan preview and approval** before side effects (bound to the plan hash); undo/rollback when possible; citations/sources; cost/limits visible; clear "AI-generated" labeling; easy human escalation; never auto-execute destructive actions |
| **Voice/avatar** | Live-mic indicator, push-to-talk option, captions/transcripts, barge-in, text fallback (`FRONTEND_MOBILE` §12) |

---

## 12. Internationalization, localization and content design

* **Message keys** only (no literals); ICU MessageFormat for plurals/gender/select; no sentence concatenation; keys carry context notes and screenshots for translators.
* **`Intl`** for dates, numbers, currency, relative time, lists, collation; user-selectable locale and time zone; pseudo-locales (`en-XA`, `ar-XB`) in CI; **text expansion 30–40%** layouts; CJK line breaking; no fixed-width text containers.
* **RTL**: logical CSS properties, mirrored icons where directional, chart axes and tables mirrored, bidi isolation for mixed content (`<bdi>`).
* **Units/formats**: user preference for units/date formats; fiscal calendars configurable.
* **Content design**: plain language (grade ~8 for general UIs), verbs on buttons ("Save changes", "Delete lead"), error formula (what happened + why + what to do), consistent terminology glossary, no jargon in consumer variants, tone guidelines per variant (Game playful but accessible; Market clear and trustworthy; Admin precise).
* Legal text (ToS/privacy/consent) is **versioned**, localized by counsel-approved translations; re-consent flows.

---

## 13. Accessibility engineering

### 13.1 Engineering rules

* **Semantics first**: headings hierarchy, landmarks (`header/nav/main/aside/footer`), lists, buttons vs links; ARIA only for gaps, following **WAI-ARIA Authoring Practices** patterns (dialog, menu, combobox, tabs, grid, tree, disclosure).
* **Keyboard**: everything operable; logical tab order; no keyboard traps; custom shortcuts documented and remappable; shortcuts don't conflict with screen readers/OS.
* **Focus management**: move focus into dialogs/drawers and return on close; on route change focus the page heading/main; skip links; focus not obscured by sticky elements.
* **Live regions** for async results/toasts (`polite` by default, `assertive` rarely); announce validation errors and bulk-action outcomes.
* **Text & layout**: support zoom to 200% and **reflow at 320 CSS px width** (1.4.10); text-spacing overrides (1.4.12); no horizontal scrolling for text; orientation not locked.
* **Targets & gestures**: ≥ 24 px minimum (2.5.8), single-pointer alternatives to drag (2.5.7), no path-based gestures as the only path.
* **Auth & forms**: accessible authentication (3.3.8): allow paste/password managers/passkeys; redundant entry minimized (3.3.7); consistent help (3.2.6).
* **Media**: captions, transcripts, audio descriptions where required; no auto-play audio.
* **Motion/flash**: nothing flashes > 3×/s; reduced-motion alternatives.
* **Mobile**: roles/labels/states/actions, grouping and focus order, dynamic type/font scale, TalkBack/VoiceOver rotor-friendly structure, large touch targets, haptics as supplement.
* **Desktop**: Electron exposes Chromium's accessibility tree; Qt via QAccessible; test with NVDA/JAWS/Narrator, VoiceOver, Orca.

### 13.2 Process

| Activity | Cadence |
|---|---|
| Automated checks (axe/lint) in CI | Every PR |
| Component-level a11y tests (Storybook) | Every component change |
| Keyboard-only walkthrough of critical flows | Every feature |
| Screen-reader audits (NVDA+Firefox/Chrome, VoiceOver Safari/iOS, TalkBack, JAWS for enterprise) | Per release train + major features |
| External accessibility audit | Annually and before major launches |
| **ACR/VPAT** and accessibility statement | Updated per release; published for procurement |
| Defect SLAs | Blocking (A/AA failures in critical flows) fixed before release; others scheduled with owner/date |

---

## 14. Performance UX

| Surface | Targets (starting points) |
|---|---|
| **Web (p75 field)** | **LCP ≤ 2.5 s, INP ≤ 200 ms, CLS ≤ 0.1**; TTFB ≤ 800 ms at the edge; initial JS per `{userType}` route within budget (e.g., ≤ 200 KB gzip for the app shell) |
| **Mobile (RN/native)** | Budgets in `FRONTEND_MOBILE` §3.2 (cold start, JS frames, memory) per device tier |
| **Desktop** | `DESKTOP_QT` §2.5 / `DESKTOP_ELECTRON` §2.3 budgets on the Floor profile |
| **Tables/charts/dashboards** | Sections 8.3, 9.4, 10.4 |

Tactics: route-level code splitting, prefetch on intent (hover/focus), skeletons that match final layout (no layout shift), image/font optimization, virtualization, web workers for heavy transforms, avoiding long main-thread tasks, React transitions for non-urgent updates, `content-visibility` for off-screen widgets, RUM (`web-vitals`) and Lighthouse CI gating regressions, perceived-performance patterns (optimistic UI, progressive loading).

---

## 15. Security and privacy UX

* **Sensitive data display**: mask by default (API keys shown once, partial identifiers), **reveal on demand** with audit, copy-to-clipboard with auto-clear where feasible, no sensitive data in URLs/titles/analytics.
* **Safe rendering**: escape/sanitize all third-party text (lead names, bios, scraped content); never `dangerouslySetInnerHTML` without a vetted sanitizer; link previews/URLs validated; file downloads typed.
* **Tenant/role clarity**: active tenant always visible; admin actions visually distinct; impersonation banners; irreversible actions require re-authentication/step-up.
* **Errors without leaks**: uniform messages for auth/reset flows; no account enumeration; rate-limit feedback with `Retry-After`.
* **Consent and permissions**: just-in-time primers, granular toggles, easy withdrawal, visible data-use explanations (location, microphone, camera, voice, face-derived data).
* **Embedded content**: strict CSP/sandbox for iframes; no third-party scripts in privileged shells.

---

## 16. Design operations and governance

* **Roles**: design-system owners, product designers, accessibility lead, UX researcher, content designer; RACI for tokens/components/patterns.
* **Contribution flow**: proposal (RFC) → design review → build → a11y/i18n/responsive review → Storybook + tests → release; patterns graduate from product code to the system after two reuses.
* **Versioning**: semver for each package; changelog with visual diffs; **codemods** for breaking changes; deprecation window with warnings.
* **Visual regression** on every component and key page states (light/dark/high-contrast/compact/RTL); baselines reviewed.
* **Research cadence**: usability tests per major feature (moderated, 5–8 participants), unmoderated benchmarks quarterly, accessibility user testing with assistive-tech users annually.
* **UX metrics**: task success, time on task, error rate, SUS/CSAT/NPS (when asked ethically), adoption of saved views/filters, support ticket themes, accessibility defect counts, dashboard load times; funnels for onboarding/registration/checkout.
* **Experimentation**: A/B tests with pre-registered hypotheses, minimum sample sizes, guardrail metrics (accessibility, errors, latency); no experiments on security/consent flows that reduce protection.
* **Design debt** tracked like technical debt with owners and SLAs.

---

## 17. Testing strategy (UI/UX)

Follows `PLAYBOOK_TESTS-codex.md`; folders `tests/<slice>/{web,native,desktop,extension}/{a11y,visual,e2e,component}/` plus `tests/_platform/ui/`.

| Level | Scope | Tooling |
|---|---|---|
| **Token build** | Contrast ratios, token references resolve, theme completeness, density limits | Script in the token pipeline (fails build) |
| **Component** | States, keyboard maps, ARIA, RTL, density, error/empty/loading | Testing Library, Storybook interaction tests |
| **Accessibility (automated)** | Rule checks per component and per page | axe-core (jest-axe/Playwright), `eslint-plugin-jsx-a11y`, RN accessibility linting |
| **Accessibility (manual)** | Keyboard-only, screen-reader scripts, zoom/reflow, high contrast, reduced motion | NVDA/JAWS/VoiceOver/TalkBack/Orca/Narrator, Accessibility Insights |
| **Visual regression** | Component and page snapshots across themes/density/locales/viewports | Playwright screenshots, Chromatic-class tools |
| **Charts** | Scale/axis correctness (unit tests), data ↔ "view as table" parity, a11y summaries, large-data performance, downsampling fidelity | Vitest + visual + perf harness |
| **Tables/grids** | Keyboard navigation, sorting/filtering, selection, virtualization focus retention, export correctness, permission masking | Playwright + unit tests |
| **Forms/CRUD** | Validation timing, error summary focus, conflict handling, unsaved-changes guard, destructive confirmations | Playwright/RNTL e2e |
| **i18n** | Pseudo-locales, RTL, long strings, plural rules, date/number formats | Visual + unit |
| **Responsive** | Viewport/container matrix, window classes, foldables | Playwright projects, device farm |
| **Performance** | Core Web Vitals, bundle budgets, list/grid/chart rendering budgets, RN frame time on floor devices | Lighthouse CI, web-vitals, Reassure/Flashlight |
| **Mobile/desktop UI** | RN (RNTL, Maestro/Detox), Electron (Playwright), Qt (Qt Test + a11y audits) | Per platform playbooks |
| **Security UX** | XSS payload corpus in all renderers, masking/reveal flows, impersonation banner, CSP compatibility | Custom + Playwright |

Gates: automated a11y violations at A/AA **fail the PR**; visual diffs require review; token/contrast failures fail the build; performance budgets fail on regression.

---

## 18. Working with Codex CLI on UI/UX

Per `PLAYBOOK_MASTER` §4–§6 and `PLAYBOOK_CLAUDE_CODE`:

* **Rules** (path-scoped): `packages/tokens/**`, `packages/ui-*/**`, `**/charts/**`, `**/tables/**`, `apps/**/screens/**` carry the invariants (no hard-coded styles, shared statuses, a11y gate, i18n keys) and link to this playbook (not `@`-imported).
* **Skills**: `new-component` (DS scaffold: component, story, tests, a11y, docs, parity entry), `new-screen` (route + shell + statuses + permissions + tests), `new-chart` (ChartFrame + data contract + a11y summary + table view + perf budget), `new-table-view` (columns, saved views, keyboard map, export, virtualization), `token-change` (DTCG edit + contrast check + visual impact), `a11y-audit` (axe + keyboard script + report), `i18n-pass` (extract keys, pseudo-locale run).
* **Agents**: `ux-reviewer` (heuristic evaluation, states coverage, content design), `a11y-reviewer` (WCAG 2.2 AA checklist, keyboard/SR scripts), `visual-diff-reviewer` (screenshots across themes/locales); run them in the **review fan-out** of the feature-delivery graph (`MASTER` §6.1) with clean contexts and reproduced findings.
* **Design-to-code**: Figma MCP supplies structure and token names; Codex composes existing primitives; screenshot loops (Playwright) verify; deviations require DS owner approval.
* **Specs** for UI features list: statuses covered, permissions/explanations, keyboard map, a11y notes, i18n/RTL, responsive behavior, density, performance budget, chart/table choices, analytics events, and test levels per AC.

---

## 19. Anti-patterns (reject in review)

| Anti-pattern | Why it fails |
|---|---|
| Hard-coded colors/spacing/fonts; per-app one-off components | Drift, theming and a11y regressions |
| Placeholder-as-label, color-only status, low-contrast "subtle" text | Fails WCAG; unusable for many users |
| Div-based buttons/links/tables without roles and keyboard support | Inaccessible |
| Data grids that only work with a mouse; unvirtualized 10k-row tables | Exclusion and jank |
| Charts as images/canvas with no text alternative or table view | Inaccessible and unusable in exports |
| Dual axes, truncated bar axes, 3D pies | Misleading encodings |
| Client-side filtering to "secure" data; hiding authorization in the UI | Confidentiality failure |
| Dashboards with 20+ widgets and no hierarchy, no "as of" | Cognitive overload and mistrust |
| Business metrics recomputed in dashboards without a governed layer | Conflicting numbers |
| Modals for everything; confirmation dialogs for non-destructive actions | Friction and fatigue |
| Silent failures, toast-only errors, lost form input | Data loss and confusion |
| Infinite scroll without position/state restoration and keyboard access | Disorientation |
| Pixel-perfect iOS clones on Android (and vice versa) | Platform friction |
| Dark patterns in consent/cancellation | Legal and trust risk |
| Auto-executing agent actions without plan preview/approval | Unsafe automation |
| Embedding third-party BI without CSP/tenant-scoped tokens | Data leakage |
| Skipping reduced-motion/high-contrast/RTL/zoom checks | Late, expensive remediation |

---

## 20. Definition of done and checklists

### 20.1 Screen/feature DoD

- [ ] Uses tokens and DS components only; no one-offs without DS approval.
- [ ] All shared statuses implemented; permission-aware controls with explanations; correlation ID on errors.
- [ ] Keyboard map documented and tested; focus management correct; screen-reader pass done.
- [ ] Contrast, target sizes, zoom/reflow (320 px), reduced motion, high contrast verified.
- [ ] Strings are keys; plurals/dates/numbers via Intl; RTL and pseudo-locale checked; long strings fit.
- [ ] Responsive/adaptive behavior verified (container/window classes, density modes).
- [ ] Performance within budgets (CWV or device-tier budgets); skeletons match layout.
- [ ] Forms: labels, validation timing, error summary, unsaved-changes guard, conflict handling.
- [ ] Tables: semantics/ARIA, virtualization, saved views, bulk actions, export respects permissions.
- [ ] Charts: task-appropriate type, honest axes, summary + "view as table", color-independent encodings, "as of".
- [ ] Analytics events defined without PII; consent respected.
- [ ] Storybook stories, interaction/a11y/visual tests, docs and parity entries updated.

### 20.2 Release checklist

- [ ] Automated a11y and visual suites green; manual audit items closed or waived with owner/date.
- [ ] ACR/VPAT and accessibility statement updated.
- [ ] Token contrast and theme completeness checks green; high-contrast and dark themes verified.
- [ ] Performance budgets met on floor devices; bundle budgets met.
- [ ] Localization complete for supported locales; RTL verified if shipped.
- [ ] Dark-pattern and consent review done; privacy copy matches behavior.

### 20.3 Design-system acceptance checklist

- [ ] DTCG tokens are the single source; Style Dictionary outputs for web, RN, Qt, native, TUI; CI contrast gates.
- [ ] Primitives/components/patterns/templates with documented APIs and parity matrix.
- [ ] Storybook with interaction + a11y + visual tests; CODEOWNERS and RFC process live.
- [ ] Chart frame, palette tokens, table/grid wrappers, CRUD/form patterns, dashboard templates available.
- [ ] Versioning, changelog and codemod/deprecation policy enforced.

---

## Appendix A — Token example (DTCG 2025.10 style; verify exact color object syntax for your tool versions)

```json
{
  "color": {
    "$type": "color",
    "brand": { "primary": { "$value": { "colorSpace": "srgb", "components": [0.0, 0.4, 0.8], "hex": "#0066cc" } } },
    "semantic": {
      "surface":    { "$value": "{color.neutral.0}" },
      "on-surface": { "$value": "{color.neutral.900}" },
      "primary":    { "$value": "{color.brand.primary}" },
      "danger":     { "$value": "{color.red.600}" },
      "focus":      { "$value": "{color.brand.primary}" }
    },
    "data": { "1": { "$value": "#0072B2" }, "2": { "$value": "#E69F00" }, "3": { "$value": "#009E73" }, "4": { "$value": "#CC79A7" } }
  },
  "space": { "$type": "dimension", "1": { "$value": "4px" }, "2": { "$value": "8px" }, "3": { "$value": "12px" }, "4": { "$value": "16px" } },
  "motion": { "duration": { "$type": "duration", "fast": { "$value": "120ms" }, "base": { "$value": "200ms" } } }
}
```

Pipeline: `tokens/*.json → Style Dictionary → css/variables.css · rn/tokens.ts · qt/tokens.qss+qml · tui/palette.json · docs/tokens.md` with a contrast-check step that fails on violations.

## Appendix B — Accessible chart pattern

```html
<figure aria-labelledby="c1-title" aria-describedby="c1-summary">
  <figcaption id="c1-title">Revenue by month (USD), as of 2026-11-19 09:12 UTC</figcaption>
  <div role="img" aria-label="Line chart of monthly revenue">…svg/canvas…</div>
  <p id="c1-summary">Revenue rose 12% in Q3; EMEA contributed most of the growth; November is incomplete.</p>
  <button aria-pressed="false">View as table</button>
  <table hidden>…accessible data table with headers and units…</table>
</figure>
```

## Appendix C — ARIA grid keyboard map

| Key | Action |
|---|---|
| `Tab` / `Shift+Tab` | Enter/leave the grid (single tab stop) |
| `←` `→` `↑` `↓` | Move cell focus |
| `Home` / `End` | First/last cell in row |
| `Ctrl+Home` / `Ctrl+End` | First/last cell in grid |
| `PageUp` / `PageDown` | Move by a page of rows |
| `Enter` | Edit cell or activate primary action |
| `Esc` | Cancel edit / close popup |
| `Space` | Toggle row selection |
| `Shift+↑/↓` | Extend selection |
| `Ctrl+A` | Select all (page, then all-matching with explicit confirmation) |
| `F2` | Edit cell (alternate) |

## Appendix D — CRUD screen state machine

```text
list.loading → list.ready | list.empty | list.error | list.forbidden | list.offline
list.ready → detail.loading → detail.ready | not-found | forbidden
detail.ready → form.editing (version captured) → form.submitting → success (toast + refresh) | validation-error (field errors, focus summary) | conflict (review/reload/overwrite) | error (retry)
detail.ready → delete.confirming → deleting → archived (undo window) | error
Any state: policy-blocked (managed policy/kill switch), session-expired → re-auth → restore state
```

## Appendix E — Dashboard state model (URL as state)

```text
/app/analytics/overview?range=last_28d&compare=prev_period&segment=tenant:all&filters=stage:qualified&view=exec
state: { range, compare, tz, segment, filters[], sort, selectedWidget, drill[] }  → serialized in the URL; saved views store the same object
widget contract: { id, title, units, metricRef, grain, dataQuery, vizType, a11ySummary, definitionUrl, refreshPolicy }
```

## Appendix F — UX heuristics checklist (adapted)

Visibility of system status · match with the real world (domain language) · user control and undo · consistency and standards (tokens/patterns) · error prevention (constraints, confirmations) · recognition over recall (visible options, recent items) · flexibility and efficiency (shortcuts, bulk actions, saved views) · aesthetic and minimalist design (signal over noise) · help users recover from errors (clear messages, next steps) · help and documentation (contextual, searchable) · plus: accessibility, performance, privacy and permission clarity.

## Appendix G — Palettes (starting points; validate contrast in your backgrounds)

| Use | Colors |
|---|---|
| **Categorical (color-blind-safe, Okabe–Ito)** | `#000000` `#E69F00` `#56B4E9` `#009E73` `#F0E442` `#0072B2` `#D55E00` `#CC79A7` |
| **Sequential (viridis samples)** | `#440154` `#3B528B` `#21918C` `#5EC962` `#FDE725` |
| **Diverging** | Blue–white–orange or purple–white–green; avoid red–green only; center at a meaningful midpoint |
| **Status** | Success/warning/danger/info with icons and text; never color alone |

## Appendix H — Parity matrix template

```markdown
| Component | Web | RN | Qt | Android native | iOS native | A11y notes | Tests |
| Button | native | adapted | native style | M3 | SwiftUI | role/focus/target size | story+axe+visual |
| DataGrid | TanStack/AG | list/cards | QTableView | LazyColumn | List | ARIA grid vs list semantics | keyboard+virtualization |
| ChartFrame | SVG/canvas | Skia | QPainter/Qt Graphs | canvas | Swift Charts | summary + table view | scale+a11y+visual |
```
