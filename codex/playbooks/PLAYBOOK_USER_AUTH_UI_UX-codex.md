---
id: USER_AUTH_UI_UX
version: 2.0.0
status: draft
last_reviewed: 2026-12-27
review_cadence_days: 30
owner: design-system + frontend + accessibility
depends_on: [UI_UX]
---

# React web UI/UX playbook · Signed-in workspace and authentication

<!-- Generated from PLAYBOOK_USER_AUTH_UI_UX.md by generate-playbooks-codex.py. -->

> **Codex CLI** · [Catalog](../README-codex.md) · [Shared source](../../PLAYBOOK_USER_AUTH_UI_UX.md)
>
> Use `codex-ollama` or `codex-openai`. Route `src/**/user/**`, `src/**/account/**` through `$recon` and record the applicable checks in `$spec-verify`.

## Parts

This playbook is split so each file stays navigable. Sections keep
their original numbers; a reference to a section not in this file lives in a
sibling part.

| Part | File | Covers |
|---|---|---|
| 1 | [`PLAYBOOK_USER_AUTH_UI_UX-codex.md`](PLAYBOOK_USER_AUTH_UI_UX-codex.md) | U01. Route the user to the right work … U08. Tables, grids and paginators |
| 2 | [`PLAYBOOK_USER_AUTH_UI_UX_PART2-codex.md`](PLAYBOOK_USER_AUTH_UI_UX_PART2-codex.md) | U09. Selection, detail and record changes … U18. Review scenarios and definition of done |


**Design for a full working session.** A person opens a shared view, signs in, inspects a change, finds the underlying records, saves a draft, resumes it on a narrower screen and leaves safely. Each transition must preserve the right work for the right account.

**Edition 2** combines the signed-in workspace in Part I with the complete access, recovery and device-pairing specification in Part II. The companion **USER_AUTH_UI_UX_VISUAL_GUIDE.pdf** has a linked index on page 1. Page numbers below refer to that edition. All interface examples are in English.

**Scope** · React web UI and interaction design for an end user. The workspace uses the existing user layout and the access flows use the auth layout. An admin console, identity protocols, network configuration and service implementation are outside this UI/UX brief. Surface names come from the supplied front-end references wherever available. Proposed controls, illustrative brands, dates, values, thresholds and supported capabilities must be matched to the actual product before release.

| Start with the task | Design contract | Visual guide |
|---|---|---|
| Arrive after login and choose navigation | U01–U03 | 2–5 |
| Search, change language, switch workspace and review updates | U03–U04 | 5–7 |
| Build dashboards and linked D3 charts | U05–U06 | 2–4, 8–10, 26 |
| Monitor an SSE feed and handle interruptions | U07 | 3, 11, 13 |
| Work through records, pagination, selection, detail and modal actions | U08–U10 | 12–15 |
| Design a form and a multi-step wizard | U11–U12 | 16–21 |
| Manage personal settings and connected devices | U13 | 22, 44 |
| Adapt screens, feedback, imports and project views | U14–U16 | 23–26 |
| Hand off and test a React implementation | U17–U18 | Use the linked examples on page 1 |
| Sign in, create an account, recover access or verify identity | Part II §§1–8, 10 | 27–36 |
| Pair a device and manage sessions | Part II §§9, 11–16 | 37–44 |

**Required** protects task completion, access, privacy or user choice. **Default** is a starting point that can adapt to the product. **Conditional** applies only when the service supports it and the person can use it. A visible control needs a real outcome, an unavailable state or a clear explanation.

# Part I · Signed-in workspace

### Three walkthroughs in the visual guide

The PDF links illustrate navigation through screen examples. They do not submit forms or connect to a service. Use **Index** in the footer to return to the task list.

- **Investigate an increase.** On page 2 select **Organic** to reach page 8. Choose **View 168 leads** to inspect the narrow list on page 23. Open **Rowan Lee** for the detail drawer on page 14.
- **Review a bulk change.** On page 12 follow the header checkbox to page 15. The example jumps ahead to a reviewed selection with two exclusions. Follow **Archive 418 leads** to the partial result on page 21.
- **Schedule an email.** Use **New campaign** on page 2, then the forward actions on pages 17–20. On Review use **Edit** to revisit a step. Page 21 shows confirmation and two other possible outcomes.

## U01. Route the user to the right work

Choose the appropriate destination for the active request after authentication. An unfinished device authorization goes to review before an ordinary home screen. A success screen is useful only when it explains something the user still needs to do.

| Arrival | First useful view | Preserve | Recovery |
|---|---|---|---|
| Valid protected link | Requested record, report or draft in its authorized workspace | Safe filters, tab and destination | If access changed, show an access explanation and a route home |
| Pending device request | Device review in Part II §9 | Valid request and intended account | Expiry offers a new code on the initiating device |
| Session expired during editing | Reauthentication followed by the same permitted draft | Current step and safe edits where recovery is supported | On account change, protect the previous user’s work |
| Several workspaces, no clear target | Workspace chooser with name and role | Last permitted choice when appropriate | Empty membership offers help or an invitation path |
| New workspace with no data | Welcome panel and one genuine first action | Setup progress and skip status | Offer a sample view only when clearly labeled |
| Returning user without a deep link | Personal default view, otherwise Overview | Saved view, density, locale and navigation preference | Reset a stale preference to an accessible default and explain why |

**First-run example** · “Welcome to North Studio. Start by adding your first lead.” Offer **Add lead**, **Import a file** when supported, and **Explore later**. A viewer sees an invitation to open a shared report or contact the workspace owner. Keep setup help available after dismissal.

### The information hierarchy

| Level | Typical contents | User expectation |
|---|---|---|
| Product | Brand, active workspace, account and help | “Where am I, and who am I acting as?” |
| Primary navigation | Overview, Leads, Campaigns, Projects, Activity | “What kind of work can I do?” |
| Current page | Breadcrumb, heading, contextual sentence, primary action | “What is my next step?” |
| View controls | Date, segment, saved view, table filters, view mode | “Which data am I seeing?” |
| Local tools | Chart menu, row actions, contextual drawer, inline editor | “What will this change affect?” |

Keep **Profile** and **Workspace** distinct. A language choice can follow the person. A project filter belongs to one workspace. A permission change applies immediately to the visible experience. A chart, a search result and an already-open drawer must agree on whether a record is available.

## U02. Choose a shell and define its density

| Layout | Navigation | Account location | Best fit | First element to collapse |
|---|---|---|---|---|
| A · Analytical workspace | Labeled left sidebar and utility bar | Bottom left, opens upward | Frequent changes between modules and saved views | Decorative labels and secondary shortcuts, then sidebar text |
| B · Operations workspace | Compact left rail and persistent top bar | Top right, opens downward | Charts, event queues and narrow split views | Ancillary metrics, then the rail becomes a drawer |
| C · Executive workspace | Horizontal primary navigation, optional local sidebar | Top right | Few destinations, long-range reviews and presentation mode | Low-priority destinations move into More |

Use one account trigger per visible shell. If the sidebar disappears, expose the same account actions through the mobile header or More. Never make a person expand a temporarily hidden desktop rail to sign out. A workspace can offer a layout preference, but the account menu should stay in the chosen position across pages.

### Layout tokens for implementation

These dimensions are starting values in CSS pixels. Use available content width, text expansion and zoom to decide when to switch layouts. Keep semantic tokens for density, surface, stroke, focus, selected state and chart marks.

| Region | Comfortable | Compact | Narrow or high zoom |
|---|---|---|---|
| Navigation | 232–264 sidebar, 56–64 top bar | 64–80 rail, 52–56 bar | Header, bottom destinations and a labeled drawer |
| Main content | 12 columns, 24 gap, 24–32 outer padding | 12 columns, 16 gap, 16–24 padding | 4 columns, 12–16 gap, 16 outer padding |
| Type | 28–32 page title, 18–20 panel heading, 16 body | 24–28 title, 14–16 data labels | Keep body readable, let headings wrap |
| Table | 48–56 row, 40–48 header | 36–40 row with separate targets | Priority fields in a list, or a contained two-dimensional region |
| Forms | 560–720 readable column, 44–48 control | 40 controls where pointer use dominates | One column, full-width fields and keyboard-safe actions |
| Overlay | 400–520 confirmation, 480–640 editor | Resizable detail pane where useful | Full-screen step for complex work |
| Chart | 280–360 plot height, room for ticks | 200–280 with shortest meaningful labels | Reduce tick frequency before hiding context |

**Visual hierarchy.** Use neutral page surfaces, a clear selected state and one visually dominant action per task region. Use tabular figures for measures, a monospace face for IDs, restrained borders between records and text labels on status treatments. Avoid rendering every number as a competing card. Use a large trend panel and a tighter comparison panel to establish a reading order. A dark theme needs its own focus ring, dividers and series palette.

**Layer order.** Base content → sticky local controls → floating menus → modal backdrop and dialog → feedback belonging to that dialog. Keep form errors inside the active layer. A global toast may never cover an action or be the only place a failure is described.

## U03. Navigation, account and language

### Left navigation and top bar

- Put the brand and workspace context near the start. Group primary links by user task. Put pinned views below their module. Keep help and the account at a stable edge. Indicate the active destination with text weight, a marker and current-page semantics.
- A section disclosure expands children in place. A destination is a real link with browser history. Separate expand from navigate if a parent does both. Remember collapse state per user and workspace. In the rail, keep names accessible and reveal labels on keyboard focus as well as hover.
- Put workspace context, global search, language, help, updates and the optional account trigger in the top bar. Keep local filters below the page title. At depth three and beyond, show a reversible breadcrumb such as **Campaigns / Winter launch / Results**.
- A route change moves focus to the new main heading. Back from a detail returns to the prior row, page, scroll position and selected tab where possible. If the row disappeared, announce it and use the closest remaining row or list heading.
- Switching workspaces checks unsaved changes first. After confirmation, close old menus and overlays, stop displaying the old data, clear scoped selection, update the visible name and announce the switch. Ignore late results from the previous context. If the switch fails, show the actual active workspace.

### Account dropdown

| Group | Item | Outcome |
|---|---|---|
| Identity | Avatar or initials, full name, account identifier, active workspace and role | Readable context. Support long names and missing images |
| Personal | Profile, Preferences, Appearance | Open the corresponding settings view or an accessible choice |
| Account access | Security, Connected devices, Switch account | Show the intended scope and handle interrupted work |
| Support | Help, keyboard shortcuts, report a problem | Open contextual help without losing edits |
| Exit | Sign out of this browser | End the named session and follow Part II §11 |

A bottom-left menu flips upward and stays inside the viewport. A top-right menu aligns to the logical end edge. Cap tall menus and keep focus visible while scrolling. A menu button names its purpose and exposes expanded state. Enter or Space opens the menu. Arrow keys navigate a true action menu, Home and End reach its limits, Escape returns to the trigger. A simple group of ordinary links uses standard link navigation. Keep unrelated form fields out of action menus.

### Language and regional settings

1. Show the current language by name. A compact abbreviation needs the full accessible name. Make the same choice reachable from Preferences. Use each language’s own name, for example **English**, **Español** and **Português**. Flags cannot uniquely identify a language.
2. Mark the current option with a check and a selected state. Search or group a long list. Use a native select or a correctly labeled single-choice control. Provide accessible dismissal and restore focus.
3. Change interface language without resetting the active route, draft, selected records, current wizard step, range or chart point. Keep entered names and source text intact. Preserve typed numeric meaning while formatting the display.
4. Separate interface language, date and number locale, time zone, currency and measurement units. A locale change never converts money or moves a scheduled instant. If changing the time zone could move a scheduled event, show the old and proposed times and ask which meaning to retain.
5. If a bundle fails, keep the last usable language. “We couldn’t switch languages. Try again.” Announce success once. Update document language, direction, date formats, sorting, plural messages, chart summaries and accessible names together.

## U04. Search, notifications and help

### Search and command palette

| Entry | Scope | Interaction | Empty state |
|---|---|---|---|
| Search workspace / Ctrl or Cmd + K | Current workspace and allowed destinations | Search records, navigate, or open an action for review | Show recent allowed items, then suggestions |
| Search leads | Current module and active filters | Query the scoped list and reset its paginator | Show active constraints and Clear search |
| Find an owner | One form relationship | Show a keyboard-operable combobox with selected identity | Offer a supported invitation or edit the query |
| Find in activity | Loaded or server-searchable events, clearly labeled | Filter by actor, item or period | Allow expanding the range |

**Worked query** · Typing “winter” groups **Winter launch · Campaign**, **Winter launch · Project** and **View campaign results · Action**. Include enough context to disambiguate identical names. Selecting a record opens it. A consequential command opens its normal review flow. Never dispatch a destructive command from a search keystroke.

- Opening the palette focuses its labeled field. Preserve native text editing and input composition. Up and Down move through suggestions, Enter activates the selected result, Escape dismisses the open layer. Provide a visible entry for people who do not use shortcuts.
- Announce settled counts for the current query. A stale response cannot replace a newer result. Distinguish loading, no matches, permission loss and search failure. Keep the last query on retry. Clear recent results on a change of account. Exclude sensitive searches from shareable URLs and persistent history.
- A **See all results** page retains query and group. Back returns to the launching context. Make palette actions reachable through ordinary controls and use the same permission rules in both paths.

### Notifications, activity and support

**Notifications** are personal items needing attention. **Activity** is the history of permitted work in the workspace. A badge counts unread items. Group repeated updates by entity and cause, with a readable timestamp, source, consequence and destination. Marking read does not resolve a business task. Allow marking unread, opening the full center, managing channel preferences and recovering a failed mark-as-read. When a target is gone, explain what changed and offer the relevant list.

Provide Help in the same location across pages. Show a short action-specific answer first, then documentation, shortcut help or a support request. When an error can be reported, offer a copyable reference and a preview of any included details. Never include secret codes, unsaved field values or private records by default.

## U05. Dashboard composition and trustworthy numbers

| View | First question | Primary composition | Key interaction |
|---|---|---|---|
| Analytical | Which source explains the increase? | Range and comparison, KPIs, 8/4 trend and source split, detail records | Select source → inspect filtered trend → open matching records |
| Operational | Is anything falling behind now? | Stream status, rolling window, throughput, pending work and chronological events | Pause display → inspect event → check status → resume |
| Executive | Are outcomes on target? | Three outcomes, goal comparison, one annotated trend, next decision | Read definition → compare periods → open supporting report |
| Project | What is blocked and what depends on it? | Milestones, timeline, owner, blockers and activity | Select task → inspect dependency → edit if permitted |

### A reproducible analytical example

North Studio reviews **Dec 10–16, 2026 UTC** against **Dec 3–9**. This example uses a fixed cohort of unique leads created during the selected window and their recorded stage as of a stated snapshot. Each lead is attributed to one source. Won leads are included among qualified leads. These fictional values are for design review.

| Day of current window | Dec 10 | Dec 11 | Dec 12 | Dec 13 | Dec 14 | Dec 15 | Dec 16 | Total |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| All leads | 40 | 52 | 48 | 60 | 68 | 72 | 80 | 420 |
| Previous window, aligned by day | 36 | 44 | 40 | 48 | 56 | 61 | 65 | 350 |
| Organic only | 16 | 20 | 18 | 24 | 27 | 29 | 34 | 168 |

| Source | Created | Qualified | Won | Won / created |
|---|---:|---:|---:|---:|
| Organic | 168 | 56 | 18 | 10.7% |
| Paid | 126 | 36 | 12 | 9.5% |
| Referral | 84 | 24 | 9 | 10.7% |
| Direct | 42 | 10 | 3 | 7.1% |
| All sources | 420 | 126 | 42 | 10.0% |

**Acceptance example** · 420 versus 350 is a gain of 70 leads, or 20%. Organic accounts for 40% of the current total. Select **Organic**. The scope chip changes, the trend ends at 34, the KPIs become 168, 56 and 18, and **View 168 leads** opens a list with the same filters. Back restores the selected source. Clearing that chip restores 420. A change in conversion from 9% to 10% is **+1 percentage point**. An unavailable baseline gets “Comparison unavailable”. A zero denominator gets an explanation instead of a fabricated rate.

### Dashboard contract

1. Put the active workspace, data range, time zone and comparison near the heading. Explain whether a relative range moves over time. Make a partial day explicit and compare equivalent elapsed intervals. Resolve ambiguity around daylight-saving changes.
2. Show each KPI’s name, value, unit, comparison basis and direction. The definition panel gives its source, population, grain, exclusions, responsible team and last successful refresh. Show targets only when meaningful. Display governed results consistently across charts, lists and downloads.
3. Keep global filters above affected panels and a local filter inside its panel. Name an exception such as “All teams, independent of owner filter”. Show active chips, removal, Clear all and Reset to saved view. Expose unapplied changes. Back or reload restores safe committed state.
4. Use direct selection and **Apply** consistently. A quick preset can apply immediately. Expensive combinations can wait for Apply. Never leave an old value under an updated scope label. Keep previous results visible with their original label until replacement, or show a scoped loading state.
5. Give every panel a heading, short finding, freshness, definition, data alternative and permitted actions. Provide expand, export or share only when supported. A saved view records scope, layout and personal or team visibility. A shared view rechecks access on open. If editing someone else’s view is disallowed, offer Save a copy.
6. Load panels independently. A single slow query does not blank the shell. Mark incomplete results and affected summaries. Give Retry to the failed panel. After a reconnect, reconcile linked panels before presenting them as one current snapshot.

## U06. D3 visualization patterns

**React owns the rendered interface.** Use D3 scales, tick generation, layout, shape and data utilities inside chart components. Derive geometry from the measured container. Keep the legend, controls, keyboard behavior, SVG marks and equivalent HTML table in sync. Use a canvas layer for a dense plot when needed and retain accessible controls, a useful summary and a data alternative.

| Question | Visual and D3 building blocks | Required context and interaction |
|---|---|---|
| How did volume change? | Time-series line, UTC or local time scale, linear scale, line with defined points | Solid current line, dashed comparison, actual dates at inspection, explicit gaps |
| Which sources lead? | Horizontal bars, band and linear scales | Zero baseline, ordered labels, values, keyboard selection and clear filter |
| How far did leads progress? | Aligned stage bars on one linear scale | Counts, shared cohort, percentage of start and step conversion with denominator |
| Which groups differ? | Heatmap with two band scales and a sequential palette | Cell labels, legend, untouched missing cells and equivalent matrix |
| Where are outliers? | Scatterplot or histogram, linear scales and bins | Units, bin edges, count and selectable list of observations |
| When will tasks overlap? | Timeline with time scale, band tracks and milestone symbols | Start and end, dependency, owner and a table alternative |
| What is happening now? | Fixed rolling line or bars with bounded visible history | Last confirmed time, visible pause, range and resume behavior |
| What is the target gap? | Bullet or progress bar with target marker | Current, target, remaining amount and over-target treatment |

### Chart anatomy and interaction

- **Heading and finding** · “Leads by day. Volume rose from 40 to 80 over seven days.” Include the unit, range, zone, scope, last successful update and source. Explain outliers with verified events. Never imply causality from proximity.
- **Data encoding** · Bar scales include zero. Keep comparable panels on comparable scales. If a line uses a restricted range, make the axis legible. Use direct labels, strokes, shapes or textures alongside color. Maintain the same series identity after filtering. Negative values need a defensible baseline.
- **Missing values** · An observed zero is plotted at zero. An absent observation breaks the path. A pending interval is labeled provisional. An estimated point has a distinct treatment with a definition. Keep the same meanings in the table and export.
- **Inspection** · Hover, tap or a focused inspection control makes the same value available. A tooltip includes period, series, value and unit. Keep it inside the viewport, dismissible and readable on hover. A tap can pin details. Escape dismisses details without clearing the filter.
- **Keyboard** · Provide one predictable entry into inspection. Left and Right move in time, Up and Down change series, Home and End reach boundaries. Announce the selected datum on deliberate navigation. Use ordinary controls outside the chart for filtering, series toggles, range and reset. A static image role must not contain operable descendants.
- **Zoom and brush** · Provide editable range bounds and Reset zoom alongside gestures. Indicate when zoom affects just the plot. Use **Filter dashboard to this range** for a page-wide change. Do not interfere with ordinary document scrolling.
- **Alternative** · View as table exposes the same time range, units, missing values, visible series and selected filters. The table can drive the same drill-through. A compact chart summary should remain when the graphic cannot render. Avoid duplicate accessible readings of the same marks.
- **Resize and performance** · Thin ticks and shorten labels before dropping series. Keep focused points by data identity when resizing. If downsampling is necessary, preserve relevant extremes, disclose aggregation and offer an exact detail path. Suppress nonessential transitions during rapid events and reduced motion.
- **Edge cases** · One value uses a labeled dot. A flat series uses a stable readable domain. No values explain why. Comparisons of unequal lengths use explicit dates. A hidden series stays available in its toggle. A missing comparison never becomes a zero line.

### Worked cross-filter sequence

| Gesture | Visible update | State to restore |
|---|---|---|
| Select Organic by bar or equivalent button | Active source, recalculated panels and “View 168 leads” | Original date range and saved-view identity |
| Inspect Dec 16 | “Organic · Dec 16 · 34 leads” | Focused point and selected series |
| Choose View records for this day | 34 matching records if the snapshot and access agree | Dashboard selection and date |
| Open the first permitted lead | Detail with source and activity | Table sort, page, scroll and row identifier |
| Press Back twice | First the list, then the scoped dashboard | Same record focus and point when still present |

## U07. Live updates through server-sent events

Server-sent events (SSE) deliver updates from the service to the browser. The UI describes what data is confirmed, when it was last confirmed and what the user can do. Receiving a connection event alone never proves the displayed information is current. A user's save or approval is a separate action with its own result.

| Condition | User-facing example | Data behavior | Action |
|---|---|---|---|
| Initial load | “Loading current activity…” | Reserve layout and keep navigation usable | Retry after a real error |
| Snapshot loaded, stream pending | “As of 14:32 UTC · Connecting” | Display the timestamped snapshot | Refresh when supported |
| Live | “Live · Updated 14:32:08 UTC” | Apply settled updates in batches | Pause display |
| User pauses | “Paused at 14:32 · 12 new events” | Keep visible records stable and count known pending items | Review updates or Resume |
| Connection interrupted | “Reconnecting · Showing 14:32 data” | Keep the last confirmed snapshot if safe | Retry now where available |
| Stale or missing events | “Updates may be incomplete” | Mark affected panels and reconcile before claiming freshness | Refresh data |
| Offline | “Offline · Last updated 14:32 UTC” | Label cached content and explain unavailable actions | Retry when online |
| Resynchronizing | “Checking for missed updates…” | Reconcile the current scope before replacing it | Keep inspecting when safe |
| Session expired or access revoked | “Sign in again” or “Access changed” | Immediately remove protected content, even if paused | Reauthenticate or leave |
| Stream unsupported or unavailable | “Manual updates · Last refreshed 14:32 UTC” | Use a verified fallback state | Refresh |

### Rules for each surface

1. **Charts** · Use a fixed time window and stable axes. Keep the inspected point pinned. If a point ages out, explain it and offer Return to live. Break lines for missing intervals. A pause freezes presentation while the underlying delivery strategy may vary.
2. **Tables** · Hold new rows behind **12 new events** whenever insertion would move a reader, change page boundaries or affect selection. Refresh deliberately. Preserve anchors and selection by stable record ID. If exact pending counts are unavailable, say **New activity available**.
3. **Record editors** · A newer version raises “This record changed while you were editing.” Offer Review changes. Do not overwrite typed work or overwrite the server silently. Permission loss takes precedence over draft convenience.
4. **Notifications** · Coalesce bursts by entity and outcome. Announce meaningful state changes politely. Avoid narrating a ticking clock, each row or every plotted point.
5. **Resumption** · Discard duplicates and older revisions. A gap requires a trustworthy refresh. When the backlog is too large or unknown, show “Refresh to see the latest activity.” Reconcile before showing Live. Ignore messages belonging to an earlier account, workspace, filter or signed-out session.
6. **Freshness policy** · Each metric declares its expected cadence and stale threshold. An idle stream can be healthy. Use available confirmation and freshness evidence. If the product cannot establish freshness, show a timestamp and an unknown state.
7. **During an interruption** · Preserve the distinction between the reader’s pause and a service failure. “Paused · Connection lost” must stay paused after recovery. A retry never submits a pending form or repeats a bulk action.

**Walkthrough** · At 14:32 UTC the reader pauses on event E104. Twelve events arrive. The row under the pointer stays E104. The stream drops and recovers. The display stays paused. Resume reconciles missed activity, reports the number available if known and offers Jump to latest. A workspace switch clears that count.

## U08. Tables, grids and paginators

### Record list anatomy

**Leads** → saved view and scope → local search, filters, column controls and export → applied chips → selection bar when needed → named table → stable footer with result range, page size and navigation.

- Use a semantic table with named headers, a caption, sortable header buttons and the active sort direction for ordinary lists. Put the main record link in the identity column. Checkboxes, links and row menus have independent actions. Name actions by record, for example “More actions for Rowan Lee”.
- Reserve a keyboard-managed data grid for spreadsheet-like interaction. Tab enters the grid as one stop. Arrows move cells, Home and End reach row limits, Ctrl+Home and Ctrl+End reach grid boundaries when known, Page Up and Page Down move by viewport. Enter or F2 edits, Escape cancels an edit and Space toggles selection on selectable cells. Preserve normal editing keys inside inputs.
- Pin identity and key actions only when enough width remains. Right-align numbers with tabular figures. Keep units in headers and dates unambiguous. Reveal clipped values through a focusable or expandable alternative. Separate summary totals from page subtotals.
- Provide show, hide, resize, reorder, pin, density and Reset columns where supported. Offer keyboard alternatives to dragging. Save private preferences per account, workspace and view. Revalidate a shared column set against current permissions.
- Treat query, sort, filter, column visibility and pagination as different controls. Use readable chips and **Clear all filters**. Keep the current selection explicit. Filter, sort or page-size changes reset the page or cursor. Preserve safe filters and sort in the route, and restore them on Back.
- Large grids may virtualize rows. Keep focused items and their indexes stable. Announce row positions where known. Provide a paginated alternative when virtualized navigation prevents access.

### Pick the right paginator

| Property | Numbered pages | Cursor navigation |
|---|---|---|
| Use | Known total and supported direct jumps | Changing queues, live event streams or unknown totals |
| Display | “11–20 of 420” · Previous · 1 · **2** · 3 · … · 42 · Next | “10 events shown” · Newer · Older, with a clear chronological order |
| Page size | Supported values, for example 10, 25, 50, 100 | Supported limits. A new size starts a fresh window |
| Boundaries | Disable Previous on the first page and Next on the last | Enable directions only when a valid cursor or supported history exists |
| Navigation | Current page has an accessible current state. Ellipses are noninteractive unless labeled as a jump | Do not invent a total, last page or direct jump |
| Return | Restore a valid page, range and anchor | Restore an allowed position. An expired cursor offers Return to latest |
| Live inserts | Preserve the reading position and show pending updates | Group new events behind an explicit refresh control |

**Examples to test.** With 420 results and 10 per page, page 2 shows 11–20 and page 42 shows 411–420. Choose 25 per page and return to 1–25. Filtering to 168 at 25 per page yields 7 pages and 151–168 on the last. With zero results, show **0 results** and hide unavailable jumps. If the last row on the final page disappears, move to the last valid page and announce the change.

Only commit page labels when the corresponding records arrive. While a request is pending, prevent duplicate navigation and announce loading without moving the footer. A failed request keeps the old rows and page label with Retry. The latest valid query wins. A cursor or sensitive search fragment must never leak through a copied link.

---

> Continues in [`PLAYBOOK_USER_AUTH_UI_UX_PART2-codex.md`](PLAYBOOK_USER_AUTH_UI_UX_PART2-codex.md).
