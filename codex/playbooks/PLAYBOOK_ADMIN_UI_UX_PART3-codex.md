---
id: ADMIN_UI_UX_PART3
version: 1.0.0
status: active
last_reviewed: 2026-12-27
review_cadence_days: 30
owner: design-system + frontend + accessibility
depends_on: [ADMIN_UI_UX]
---

# PLAYBOOK_ADMIN_UI_UX_PART3-codex.md — React web UI/UX playbook · Administrator console (part 3)

<!-- Generated from PLAYBOOK_ADMIN_UI_UX_PART3.md by generate-playbooks-codex.py. -->

> **Codex CLI** · [Catalog](../README-codex.md) · [Shared source](../../PLAYBOOK_ADMIN_UI_UX_PART3.md)
>
> Use `codex-ollama` or `codex-openai`. Route `src/**/admin/**` through `$recon` and record the applicable checks in `$spec-verify`.

> Part 3 of 3. Main entry: [`PLAYBOOK_ADMIN_UI_UX-codex.md`](PLAYBOOK_ADMIN_UI_UX-codex.md). Covers: A21. Authentication and return paths … Reference material.

## A21. Authentication and return paths

Reuse the existing user and authentication playbooks for sign-in pages, contextual dialogs, account creation where available, recovery, provider access, verification, MFA and pairing. The administrative layer must preserve who is acting and which scope they are authorized to return to.

| Moment | UI treatment | Return rule |
|---|---|---|
| First sign-in or deep link | Full page with recognizable brand, sign-in methods and safe destination context. Offer Google only where configured | Re-evaluate access. Open the intended read view if permitted, otherwise use the permitted overview |
| Registration or invitation | Offer public registration only when supported. An invitation names the target context after verification | Completing registration does not confer administrator rights. Show pending or missing access plainly |
| Forgot password | Use a neutral result, accessible reset form and expired-link recovery | After reset, return through the normal identity and scope checks |
| Verification or MFA | Show the reason, target identity where appropriate, accessible code input, available alternatives and retry behavior | Return to a fresh review. A successful check alone never commits the proposed change |
| Sensitive change | If required by the product, open a focused verification step with the action, scope and consequence visible | Resume with the same actor and valid target version. Use a deliberate final button after verification |
| Device pairing | Ask for the intended workspace URL and show the resolved destination. Request the code from the initiating device, then show account, device and requested access | Let the user approve or cancel. Show expired, invalid, already used and wrong-account outcomes. Pairing grants only the approved connection |
| Session expiring | Explain the remaining session and offer **Continue session** when supported | If expired, replace private views with sign-in. Do not keep confidential information behind a translucent prompt |
| Different identity returns | Explain that the prior task belonged to another account without revealing its contents | Start a clean authorized view. No old private draft, selection, result snippets or previous permission assumptions |
| Sign-out | Distinguish sign-out on this device from ending other sessions. Define how ongoing submitted work can be located | Clear private UI state. Browser Back must not reveal the previous console |

**URL and code experience.** Use a clearly labeled workspace URL field, a visible resolved host and one paste-friendly code input with a visible format example where the product supplies one. Keep an accessible label when the code is visually segmented. Keep codes out of URLs, analytics, history and support text. Offer **Change workspace**, **Use a new code** and **Cancel**. For an unsolicited pairing request, give the person a safe way to reject it. Keep the initiating device's pending, approved, expired and canceled states consistent with the browser.

**Personal settings and administrative settings are separate.** Personal preferences govern the administrator's language, time zone, theme, notification delivery, sessions and connected devices. Policies govern a wider audience. Before a change to a shared default, display exactly who inherits it, which overrides remain and whether approval is needed.

## A22. Visual system, responsive layouts and accessibility

Use the project's existing brand, isotype, light and dark themes and semantic tokens. The sample uses DM Sans, a navy sidebar, restrained blue actions and a warm highlight for priority counts. These are illustrative design values. Map to shared tokens before implementation and validate the actual foreground/background pairs and states.

| Design role | Example starting point | Use |
|---|---|---|
| Canvas and surface | Light #F3F5F9 / #FFFFFF · Dark #0E1826 / #19273C | Separate working surfaces with whitespace and a fine border |
| Primary text and secondary text | Light #16263D / #53657A · Dark #F4F7FD / #B5C4DB | Keep explanatory copy, dates and units legible |
| Navigation | #11243B with light text, current route in strong blue and a leading indicator | Make expanded, active, hovered and focused states distinct |
| Action and link | #284EC6 on light, #A9BDFF on dark. Filled primary button with white text on deep blue | Use one prominent commitment in a decision area |
| Status | Light success text #096657, attention #96420D, destructive action #AA2C38 | Pair with words and icons. Status meaning stays stable across modules |
| Type hierarchy | Page 28–32 px, KPI 28–36, section 17–20, body 14–16, supporting detail 12–14 | Use tabular digits and normal case. Scale with user text settings |
| Layout | 4 px spacing unit, 8/12/16/24/32 rhythm, 8–12 px surface radius | Keep dense data aligned. Avoid unnecessary nested panels |
| Motion | Short 120–180 ms feedback, optional 180–240 ms panel transitions | Preserve focus and reading order. Remove nonessential motion when requested |

### Layout variants

| Available width | Composition | Priority |
|---|---|---|
| Wide desktop, roughly 1440 px and above | 238–264 px persistent left accordion, top toolbar, three KPIs, charts in two columns, full table and optional inspector | Let operators inspect the record while retaining the charts when enough space remains |
| Laptop, roughly 1031–1439 px | 212–238 px sidebar, compact header, two charts until labels collide, fewer optional columns | Preserve name, tenant, state and action. Move secondary information to details |
| Tablet, roughly 801–1030 px | Drawer navigation, header account, two or one chart columns based on inner width | Wrap filters, keep actions labeled and use the same subsection path |
| Small screens, 320–800 px | Single column, menu and account within reach, readable chart and exact values, responsive rows and full-screen reviews | Show the question and action count early. Expose all data in labeled rows or a clearly bounded table scroll area |

Use actual content width and zoom to choose the transition. A small laptop at high zoom should receive the narrower layout. On narrow displays keep the second chart and table reachable by scrolling, with section links near the top. Preserve a **Show insights** path during long tasks. Do not rely on hover, a swipe gesture or color alone.

### Accessibility acceptance target

Target WCAG 2.2 AA for the production experience. Check standard text at 4.5:1, large text at 3:1 and meaningful non-text boundaries and graphics at 3:1 against adjacent colors where applicable. Use 44 × 44 CSS px as a comfortable touch design target, especially for mobile actions. Check the WCAG AA target-size criterion and its exceptions for compact controls. Use visible focus indicators that work against both the page and the sidebar.

- Provide skip links, navigation and main landmarks, one primary heading, ordered subheadings, stable focus and visible keyboard paths to every decision.
- Include the chart conclusion, values table and equivalent controls. Confirm the meaning of bars, points and series in forced colors and grayscale.
- Test keyboard-only operation, representative screen readers, 200% text resizing, 400% browser zoom, 320 CSS px reflow, mobile keyboard input and reduced motion. Allow necessary two-dimensional scrolling within data regions while keeping the page usable.
- Use persistent labels, autocomplete where appropriate and paste-friendly verification. Errors identify the field and correction. Keep important success and failure messages available after live announcements.
- Include table header relationships, sort direction, current page, mixed selection state and descriptive row control names. Provide programmatically associated labels for stacked rows.
- Check long names, translated text expansion, plural forms, bidirectional content and time zones. Leave identifiers in their original form. Maintain a readable local format and precise time reference.

## A23. Feedback and English microcopy

Write the action as a verb plus its object. State scope and consequence in plain language. Avoid vague “Proceed?” prompts. Where relevant, show when the result should be checked. Use customer-safe explanations and references instead of internal exception text.

| State | Example English copy | Visible recovery |
|---|---|---|
| First use | “No members yet. Invite someone to North Studio to get started.” | **Invite member** if authorized |
| Healthy queue | “No failed jobs in this scope. 12 jobs are available to inspect.” | **View all jobs** |
| No matches | “No flagged members match this search.” | **Clear search** · **Clear filters** |
| Chart unavailable | “We could not load the trend. The current record list is available.” | **Retry chart** |
| No historical coverage | “Tracking started on Dec 14. Earlier dates have no recorded values.” | **View available dates** |
| Pending refresh | “The list has 4 updates. Your selection is unchanged.” | **Review updates** |
| Invalid value | “Enter an allowance greater than the current 100 GB.” | Focus the allowance and retain the remaining fields |
| Unsaved edit | “Discard your changes to Rowan Lee’s assignment?” | **Keep editing** · **Discard changes** |
| Action blocked | “This is the last eligible owner of North Studio.” | **Review ownership** |
| Read-only | “You can inspect these records. An administrator can change their status.” | **View details** |
| Critical scope | “This change affects 3 tenants and 24 members.” | **Inspect affected records** |
| Review pending | “Your request is awaiting review. The current limit still applies.” | **View request** |
| Removed from the list | “Access suspended. Rowan Lee no longer matches Flagged.” | **View membership** |
| Service interruption | “The last confirmed snapshot is from 14:32 UTC.” | **Refresh now** |
| Unconfirmed result | “We could not confirm the change. Check activity before trying again.” | **Check activity** |

Only describe an outcome that is known. Reserve destructive styling for the actual consequential commitment. Use normal styling for inspection and intermediate steps. Keep a text label alongside badges, distinguish acknowledgement from resolution and use the exact count that was reviewed.

## A24. React handoff

Follow the existing design-system, UI/UX, user-auth and front-end references. Reuse their branding, component accessibility and common behaviors. The following mapping identifies existing names in the supplied front-end plan. New screen names are proposals. This playbook specifies observable behavior, states and visual ownership.

| Responsibility | Supplied names or conventions | Application to this console |
|---|---|---|
| Shared admin frame | `AdminLayout`, `AdminOverviewPage` | Host the left accordion, global tools, tenant identity, focus restoration and cross-module dashboard |
| Tenant screens | `TenantsListPage`, `TenantUsersPage` | Directory and Members use the same section dashboard pattern with different evidence, columns and actions |
| Quotas, roles and pagination | `TenantQuotaD3Chart`, `UserRoleModal`, `TenantUsersPaginationBar` | Use the chart and pager in context. A role review shows effective access and the affected tenant before confirmation |
| Usage and billing | `UsageMetricsPage`, `BillingInvoicesPage`, `UsageTimeseriesD3Chart`, `InvoiceDetailsModal` | Bind the time series and table to compatible units. Keep dispute review separate from document inspection |
| Governance | `AuditLogsPage`, `SystemPoliciesPage` | Keep event details immutable. Use policy comparisons, approvals and linked case actions |
| Shared UI | Existing tokens, isotype, theme, Motion, D3.js, form controls, dialogs and pagination | Preserve consistent typography, component states, chart palette, reduced motion and keyboard behavior |
| Per-page copy | `{page}_{lang}.json` | Reuse patterns such as `admin-overview_en.json`, `tenant-users_en.json` and `audit-logs_en.json`. Include full phrases, accessible labels, chart summaries, result counts and errors |

### Proposed reusable surface contracts

| Component | Reads | Emits or displays |
|---|---|---|
| `AdminModuleAccordion` | Authorized groups, selected route, expanded groups and priority availability | Toggle group, open overview, follow child link, current-page and loading indicators |
| `AdminScopeBar` | Available tenants, current actor, environment and access summary | Request context change, search, language, notifications and account menu |
| `AdminModuleOverview` | Decision question, totals, time series, authorized child summaries and freshness | KPI group, chart pair, destination links and summary table |
| `AdminSectionDashboard` | Authorized snapshot, history, selection, worklist query and status vocabulary | Chart selection, shared filters, record list, review actions and return anchors |
| `AdminInsights` | Measure definition, unit, dates, time zone, series, missing values and current breakdown | Named D3 charts, written interpretation, tabular alternative and accessible drill-down |
| `AdminRecordsTable` | Columns, rows, stable IDs, page or cursor information and permitted actions | Sort, filter, paginate, select, inspect, request export or review changes |
| `AdminRecordInspector` | Record identity, current version, evidence, history and capabilities | Edit supported fields or launch a permitted review. Restore the original row on return |
| `AdminTransitionWizard` | Actual allowed actions, reviewed target versions, effects, blockers and current draft | Scope, impact, review, verification where required, request to commit and result |
| `AdminChangeReceipt` | Confirmed, pending, partial or unknown outcome with a reference | Visible outcome, counts, history and safe recovery |
| `AdminStreamStatus` | Snapshot time, connection state, pause intent and buffered updates | Pause display, inspect changes, apply updates, reconnect or refresh |

### Boundaries for the implementation team

- Use the project's typed routes and safe query parameters for shareable filters, sorting and pagination. Keep private drafts and bulk selection outside URLs. Restore a row by stable ID rather than its index.
- Give all surfaces the same scope and snapshot identity. Keep the selected chart category and table status in one state. Feed the sidebar, summary and charts from the same permitted definitions. Display incomplete data honestly when these are out of sync.
- Use TanStack Table with the shared page or cursor controls. Keep one owner for sorting, filtering and pagination. Avoid treating the current page as the full population when computing chart totals or selection counts.
- Use the project's form and validation patterns. Bind field errors and step transitions to the current draft. Preserve form state during unrelated chart refreshes. Recheck action eligibility and affected versions before the final commitment.
- Keep chart geometry in D3 and interactive element ownership consistent with React. Clean up observers, event listeners and animations on route or scope changes. Apply Motion to state transitions without delaying focus, obscuring content or replaying animation for every event.
- Render current view state and allowed commands. Leave permission decisions, monetary effects, retry logic, data transport and identity protocols to the product's existing authorized services. A visual role preview is confined to the example.
- Localize at page level. Translate full messages, accessible names and empty states. Use the locale for date and number formatting, preserve currency codes where ambiguity exists and use the chosen time zone explicitly.

## A25. Template for the next module

Copy this brief into a design ticket for **every** module. Complete the subsection rows once per child. Keep the decision, evidence, transition and result traceable to one another.

| Design input | Fill in before review |
|---|---|
| Module and question | Name, route, who uses it and the decision the overview helps them make |
| Accordion | Authorized label, icon, badge definition, Overview link, child order, deep-link state and mobile drawer behavior |
| Population | Record key, counting unit, tenant scope, environment, reporting period, time zone and privacy constraints |
| Module dashboard | Three KPIs, history with units, priority breakdown, interpretation, one direct route per child, summary table and missing-data behavior |
| Subsection dashboard | Named task, priority rule, second status, historical chart, distribution, exact-values alternative and filter behavior |
| Records | Visible columns, sort, filters, saved views, page or cursor rules, inspector details and selected-set behavior |
| Editable fields | Which fields, who may edit, validation, dependent effects, draft behavior and conflict handling |
| State transition | Allowed start, named action, proposed outcome, prerequisites, exclusions, reversibility and required authority |
| Multi-step review | Scope fields, impact copy, final comparison, explicit button, alternative outcomes and recovery |
| Verification | Which counts change, which historical measures stay fixed, what history shows and where focus returns |
| Resilience | Loading, true zero, unavailable, stale, pending, permission loss, session expiry, simultaneous edits and uncertain outcome |
| Evidence for sign-off | Wide and narrow layouts, keyboard walkthrough, chart data comparison, role variants and observed acceptance results |

**Example extension · Content → Publications.** The module compares Publications, Media and Scheduled releases. Publications shows submitted revisions by day and the current review stages. Selecting **Awaiting review** filters the paginated list. The inspector compares the proposed revision with the published one. **Schedule publication** collects target, effective time and reason, previews affected channels and confirms the revision. The new state is Scheduled. A separate delivery result establishes Published. A later edit to that revision requires a fresh review.

## A26. Acceptance scenarios and definition of done

These are product review scenarios. They are not a certification of the offline prototype. Exercise the common tests for each permitted module and subsection, then run the relevant domain cases.

| ID | Exercise | Expected evidence |
|---|---|---|
| NAV-01 | Toggle every module without following a link | The reading surface stays put. Each open branch exposes Overview and every permitted child |
| NAV-02 | Enter each module from the home chart and summary table | The same module, scope, question and freshest available totals appear |
| NAV-03 | Compare child tile, summary row, chart and accordion routes | The intended destination is identical. A named filter is applied only when explicitly offered |
| NAV-04 | Open a direct link and use Back and Forward | The correct accordion branch, breadcrumb, title and valid view state return. No change is submitted |
| NAV-05 | Change tenant with a selection and dirty editor | Resolve the draft first. Previous rows, totals, selections and late events cannot appear in the new context |
| NAV-06 | Search by name and ID, including an ambiguous name | Results show permitted types and tenants. Escape and return both have a clear focus destination |
| NAV-07 | Compare both account placements, language, region and theme | A single active account entry is reachable. The route, typed values, time meaning and scope remain stable |
| DATA-01 | Inspect the global sample | 12 + 11 + 11 + 16 + 11 = 61 priority records. The total is 180. The seven daily counts sum to 420 |
| DATA-02 | Visit all 15 subsections in a fresh all-tenant example | Each has 12 records. Its four status counts sum to 12. Priority matches the module summary and sidebar |
| DATA-03 | Select a status and combine it with search | The dropdown and chart agree. The table narrows. The distribution retains the overview population |
| DATA-04 | Compare a chart with its values table without a pointer | Every value, date, unit, missing bucket and meaningful action can be reached |
| DATA-05 | Test zero, missing, stale and partial data | Each state has a distinguishing explanation and recovery. No fabricated baseline or count appears |
| LIVE-01 | Pause, receive activity, disconnect and reconnect | The time and paused state survive interruption. Applying updates preserves focus and valid selections |
| LIVE-02 | Deliver an older event and repeat a confirmed change | No duplicated activity, counter change or rollback of a newer record |
| LIST-01 | Page through a bounded list, then change search and sort | Stable order, correct ranges and page reset. No empty phantom final page after a mutation |
| LIST-02 | Navigate Audit log while new events arrive | The current window stays anchored. Newer events are explicitly available |
| LIST-03 | Select five visible jobs, include all seven, exclude two | Review names exactly five targets with two exclusions. New arrivals are outside the selection |
| EDIT-01 | Edit owner or note and cancel a second edit | First save persists to the authorized view. Cancel leaves it intact. Status does not change |
| EDIT-02 | Try invalid input, Back, Escape and unsaved navigation | Errors are actionable, drafts stay in scope, and cancellation has no external effect |
| FLOW-01 | Run the priority path for every subsection | Each has Scope, Impact, Review and the correct named outcome from A09–A13 |
| FLOW-02 | Complete Rowan Lee's review with Flagged selected | Flagged 4, Suspended 2, Tenants priority 11, global priority 60. The seven-day history remains unchanged |
| FLOW-03 | Change the target version during review | Final action stops, identifies the conflict and offers a fresh comparison |
| FLOW-04 | Lose the response after a submission | The interface shows unknown outcome and a way to verify activity before any repeat |
| FLOW-05 | Mix queued, failed and ineligible targets | All outcomes reconcile to the selection. Follow-up excludes completed submissions |
| FLOW-06 | Open a case on a denied event | Denied remains 2. Follow-up count falls from 2 to 1. A second case action is replaced by a way to open the existing case |
| FLOW-07 | Submit a policy draft or a quota request | Pending review is visible. Current published policy or allowance remains in effect |
| AUTH-01 | Enter as a viewer and open a restricted URL | Authorized evidence stays readable. Restricted fields, controls and counts do not leak |
| AUTH-02 | Lose permissions or change accounts mid-review | Protected content is shielded. No stale draft, action or selection appears for a different actor |
| AUTH-03 | Expire the session, sign in again or complete MFA | Resume only a valid review. No previous action is replayed |
| AUTH-04 | Try wrong workspace, expired code and canceled device pairing | The intended device and scope remain clear. No unapproved connection appears |
| FILE-01 | Preview an export with multiple pages and restricted fields | Scope, filters, included rows, excluded fields and output status are clear |
| A11Y-01 | Complete the core workflow with only the keyboard | Accordion, charts, rows and dialogs work. Focus stays visible and returns predictably |
| A11Y-02 | Check screen reader, reduced motion, high contrast and a narrow viewport | Exact values, current step, errors, scope, status and commit action remain available |

**Ready for design sign-off** means an administrator can answer five questions from any operational screen.

1. Which account, tenant and time range am I viewing?
2. What deserves attention, and how current are these numbers?
3. Which records explain the chart?
4. What can I change, who will be affected and what will stay the same?
5. How will I know whether it worked and get back to my previous task?

Record the route, role, scope, viewport, current data state and observed result for each review. Track unresolved decisions explicitly. The production team must confirm the actual module taxonomy, permission matrix, supported transitions, approval rules, freshness thresholds and accessible behavior with real data and devices.

## Reference material

The supplied **PLAYBOOK_UI_UX-codex.md** anchors the visual system. **PLAYBOOK_USER_AUTH_UI_UX-codex.md** and **PLAYBOOK_AUTH_UI_UX-codex.md** supply the signed-in shell, shared forms and access journeys. **PLAYBOOK_FRONTEND-codex.md** and **PLAYBOOK_FRONTEND_PART2-codex.md** provide the React surface names and interaction conventions. The administrator catalog, fictional data, example counts, transitions and layouts in this edition are proposed design choices.

| Subject | Design reference |
|---|---|
| Accordion and navigation | [W3C accordion pattern](https://www.w3.org/WAI/ARIA/apg/patterns/accordion/) · [Disclosure navigation example](https://www.w3.org/WAI/ARIA/apg/patterns/disclosure/examples/disclosure-navigation/) |
| Modal behavior and multi-step forms | [W3C modal dialog pattern](https://www.w3.org/WAI/ARIA/apg/patterns/dialog-modal/) · [Multi-page forms](https://www.w3.org/WAI/tutorials/forms/multi-page/) |
| Chart alternatives and accessibility | [Complex images and equivalent data](https://www.w3.org/WAI/tutorials/images/complex/) · [WCAG 2.2](https://www.w3.org/TR/WCAG22/) |
| Data display and event vocabulary | [D3 scales](https://d3js.org/d3-scale) · [MDN guide to server-sent events](https://developer.mozilla.org/en-US/docs/Web/API/Server-sent_events/Using_server-sent_events) |
| Permission boundary | [OWASP Authorization Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Authorization_Cheat_Sheet.html) |
