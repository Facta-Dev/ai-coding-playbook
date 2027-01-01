---
id: USER_AUTH_UI_UX_PART2
version: 2.0.0
status: active
last_reviewed: 2026-12-27
review_cadence_days: 30
owner: design-system + frontend + accessibility
depends_on: [USER_AUTH_UI_UX]
---

# PLAYBOOK_USER_AUTH_UI_UX_PART2-codex.md — React web UI/UX playbook · Signed-in workspace and authentication (part 2)

<!-- Generated from PLAYBOOK_USER_AUTH_UI_UX_PART2.md by generate-playbooks-codex.py. -->

> **Codex CLI** · [Catalog](../README-codex.md) · [Shared source](../../PLAYBOOK_USER_AUTH_UI_UX_PART2.md)
>
> Use `codex-ollama` or `codex-openai`. Route `src/**/user/**`, `src/**/account/**` through `$recon` and record the applicable checks in `$spec-verify`.

> Part 2 of 2. Main entry: [`PLAYBOOK_USER_AUTH_UI_UX-codex.md`](PLAYBOOK_USER_AUTH_UI_UX-codex.md). Covers: U09. Selection, detail and record changes … U18. Review scenarios and definition of done.

## U09. Selection, detail and record changes

| User intent | Required behavior | Recovery |
|---|---|---|
| Select rows | Individual labels, indeterminate page checkbox, Shift range where supported | Keep visible count across pages and a Clear selection action |
| Select page | “10 on this page selected” | Offer **Select all 420 matching leads** only with an actionable scope |
| Select all matching | Name the filter, include exclusions, fix the reviewed scope or revalidate it | If scope changes, ask for a new review. Never silently include new arrivals |
| Open detail | A stable link opens a drawer or page with overview, activity and permitted actions | Back returns to the right list position. Direct entry works on its own |
| Edit one field | Inline edit with explicit Save and Cancel, or a short dialog | Keep invalid data beside its error. Escape restores the previous value |
| Edit linked fields | Drawer or full page with validation and a comparison path | Review newer data before committing a conflict |
| Archive | Name the entity and effect. Prefer a recoverable action | Offer Undo only while real reversal is supported |
| Delete permanently | Explain dependencies, count and permissions. Use the product’s high-risk confirmation policy | Do not offer a fictitious undo |
| Process a batch | Confirm scope and show progress, completion and exceptions | Keep failed rows available, retry only eligible failures |

**Scope example** · Select ten displayed leads, then all 420 matching. Exclude two records. The action reads **Archive 418 leads**. With 416 successes and two failures, show **416 archived · 2 need attention**. Display reasons and a link to the two remaining leads. Do not present the entire batch as successful. Changes to the filter or workspace must clear the selection with notice or require explicit preservation of a named snapshot.

## U10. Menus, drawers, modals and feedback

| Surface | Choose it for | Required exit and focus behavior |
|---|---|---|
| Tooltip | Short supplementary explanation | Trigger remains focused. Hover and focus work. Escape dismisses |
| Popover | Filter or definition with a small number of controls | Explicit Apply/Cancel when editing. Restore trigger on close |
| Menu | Immediate named actions for an account or row | Keyboard navigation and Escape. Close before opening a dialog |
| Nonmodal detail pane | Compare a selected row with its context | Keep list operable. Give a clear way back to the row |
| Modal drawer | Focused edit needing more vertical space | Inert background, contained focus, visible Back or Close |
| Dialog | One short decision, compact form or scoped preview | Named title, consequence, explicit labels, safe initial focus |
| Full page | Multi-step, deep-linked or high-density work | Browser history, progress, draft and interruption recovery |
| Toast | Noncritical acknowledgment | Announce politely. Persist any important result elsewhere |
| Banner | Offline, blocked, unsaved, outdated or partial state | Keep visible until the state changes or dismissal is safe |

**Dialog sequence.** Close the originating menu. Move focus to the dialog heading, first sensible field or least destructive action. Keep Tab and Shift+Tab inside a modal. Escape follows the safe cancel path. Backdrop dismissal is suitable only when it cannot discard work. Replace the dialog content for a second decision. Avoid stacking confirmations. On close, restore the trigger, next valid row or nearest meaningful heading.

**Unsaved work.** When the user tries to leave an edited drawer, show **Save draft and leave**, **Keep editing** and **Discard changes** according to available capabilities. A failed save keeps the draft open with a specific retry. If the service accepted an action but its result is unknown, use **Check status**. Closing a progress dialog cannot imply cancellation.

**Motion.** Use shared Motion transitions for entry and exit when useful. Focus and accessible state change with the active surface. Disable large movements for reduced motion. Avoid animating row heights or redrawing every streamed point with an entrance effect.

## U11. Forms for real work

### Form structure and states

1. **Identify the action.** Use a verb and object, short context and visible required or optional language. Keep a single reading column for most input. Pair short related fields only if mobile and keyboard order remain clear.
2. **Initialize responsibly.** Prefill known values, identify inherited defaults and explain read-only fields. Provide an explicit change path for a linked identity. Avoid asking for the same information twice.
3. **Explain before validation.** Keep persistent labels, concise format guidance and a useful example. A placeholder carries no essential instruction. Support paste, autofill and ordinary editing. Show constraints before an upload, money entry or scheduling decision.
4. **Validate progressively.** Check a field after blur when useful and all relevant fields on submit. Once invalid, recheck as the person corrects it. Link inline guidance and errors to their inputs. A failed submission focuses an error summary with links to the invalid fields. Expand collapsed sections containing errors.
5. **Preserve work.** Do not clear valid entries on a failed submission. Distinguish dirty, saving, saved, failed and conflicted states. If the service cannot save a draft, warn before leaving. Show a real saved time only after acknowledgment.
6. **Finish deliberately.** One primary action names the result. While pending, prevent duplicate submits. Distinguish success, partial completion, accepted background work and uncertain results. Return the person to the saved detail, prior list or a useful next action.

| Control | Behavior | Example correction |
|---|---|---|
| Name or identifier | Keep capitalization and composition. Explain uniqueness checks | “That name is already used in North Studio. Choose another.” |
| Email | Use an email keyboard and show why the address is needed | “Enter an address such as alex@example.com.” |
| Single or multi-select | Display selected values and an accessible remove action. Support query, loading, no matches and retry | “Choose an owner who can access this project.” |
| Radio, checkbox or switch | Use radios for an exclusive choice, checkboxes for independent selection, switches for immediate settings | “Choose when this campaign should start.” |
| Date or range | Offer typing and a picker. Name the zone and clarify inclusive ends | “Choose an end date on or after Dec 21.” |
| Amount or percentage | Keep currency or unit visible. Preserve typed precision and local separators | “Enter a budget greater than USD 0.” |
| Upload | Browse and drop, file constraints, per-file progress, pending validation and retry | “The file is missing the Email column. Download the template.” |
| Text, rich content or repeatable group | Keep keyboard navigation, accessible add/remove and reviewable preview | “Add a subject before sending a preview.” |

**Conditional sections** appear after the controlling choice. Do not submit values hidden by a different branch. Preserve recoverable input within the current permitted draft when switching back. If a changed dependency invalidates later values, explain what needs review before the next consequential action.

## U12. Multi-step wizard · Schedule a campaign

Use a dedicated page when later decisions depend on earlier answers. Keep a visible title, named steps, current step and total, saved state, Back, Continue and a safe exit. A two-field edit belongs in a short form. A long form with independent sections may be easier as one page with anchors.

| Step | Visible decisions | Gate and feedback | Forward action |
|---|---|---|---|
| 1 · Details | Name, owner, channel, workspace and approved content | Current owner and compatible content must exist | Continue to audience |
| 2 · Audience | Segment, estimated size, exclusions and eligible count | 168 matched − 8 excluded = 160 eligible. Explain a zero audience | Continue to schedule |
| 3 · Schedule | Now or later, date, local time, zone and delivery summary | Validate a real future time and any ambiguous local hour | Review campaign |
| 4 · Review | Campaign name, workspace, content, recipients, timing and Edit links | Recheck permissions, audience and timing. A change requires renewed review | Schedule campaign |
| Result | Confirmed schedule, receipt or unresolved status | Keep a route to campaign details and activity | View campaign or Check status |

### One example across every step

**Winter launch** belongs to North Studio. Alex Morgan selects Email and the approved **Winter brief**. The Organic segment currently contains 168 leads. Eight are excluded by the product’s eligibility rules. The preview shows 160 eligible recipients. Schedule delivery for **Dec 21, 2026 at 09:00 in Buenos Aires (UTC−03:00)**, equivalent to **12:00 UTC**. The review button reads **Schedule campaign**. A confirmed result says “Winter launch is scheduled for Dec 21 at 09:00.” A scheduled campaign is distinct from a delivered campaign.

### Branching, persistence and recovery

- **Navigation** · A completed step is revisitable. Mark the current step programmatically and visually. Back retains entries and does not force completion of the step being left. Continue checks the current step. On step change, update title and focus the step heading. Prevent Enter in a text field from committing the final action prematurely.
- **Conditional steps** · A Send now branch removes irrelevant date fields, changes the final verb to **Send campaign** and repeats the consequence at review. A changed channel can invalidate content and audience. Show the affected steps and recompute progress.
- **Drafts** · Save and exit confirms only after a real save. Resume from a visible Drafts list with owner, workspace, timestamp and last valid step. Recheck authorization and dependent options. An expired draft offers the supported recovery or restart path.
- **Conflicts** · A newer draft offers Review differences. Show current and proposed values next to each other. Keep each chosen value visible. Resolve dependencies again before continuing. Session interruption restores work only for the same entitled user.
- **Final review** · Edit links return to Review after correction, unless another step needs attention. If the audience changes from 160 to 158, show both values, explain the change and require a new decision. No duplicate execution after back, reload or a late response.
- **Interruption** · If the connection drops after confirmation, keep the request reference and offer Check status. If accepted as a job, show Queued, In progress and a final outcome. A person may leave a running job and return from Notifications.

**Second wizard pattern** · For a four-step import use Choose file → Map fields → Validate → Confirm import. The review decision names the actual number eligible for import. See U16 for error handling.

## U13. Personal account and workspace settings

| Section | Controls and information | Completion and edge case |
|---|---|---|
| Profile | Avatar with initials fallback, display name, contact information and read-only identity fields | Preview image changes. Show pending verification separately from confirmed email |
| Preferences | Language, region, time zone, units, default home, density, appearance and reduced motion | Preview changes, distinguish instant preferences from saved forms and offer Reset |
| Security | Available sign-in methods, verification, factor management, recovery and active sessions | Reuse Part II for checks. Explain a provider-managed field and protect access continuity |
| Connected devices | Recognizable device, app, granted access, last activity and disconnect | Link to Part II §9 for pairing. Disconnect names one device and distinguishes the current browser |
| Notifications | Per-category delivery choices, channels, quiet hours and time zone | Explain required service messages and unavailable channels. Preserve failed choices for retry |
| Workspace | Active membership, role, invitation status and contact for access | Membership changes must not expose another workspace’s records |
| Personal data | Exports, active jobs and available account closure controls | Name the scope, consequences, dependencies and actual request status |
| Plan and usage, when allowed | Current allowance, time period, usage and visible next action | Give a route to an authorized owner when changes require their role |

Show who owns a setting. Changing an interface preference cannot silently change the workspace default. A user who can edit a profile may lack permission to change membership or billing. For unavailable capabilities, remove irrelevant controls and explain restricted actions when the person can request access. Account closure, leaving a workspace, disconnecting a device and signing out are different decisions.

## U14. Responsive behavior and accessibility

### Reflow around the current task

| Surface | Wide | Intermediate | Narrow |
|---|---|---|---|
| Shell | Labeled sidebar and top bar | Collapsed rail and searchable header | Current workspace, search, More and a small set of labeled bottom destinations |
| Dashboard | Three or four KPIs, 8/4 plot pair, records below | Two KPIs per row, panels stack by priority | Heading, filters, primary measure, trend, breakdown and records in reading order |
| Table | Pinned identity and permitted columns | Hide optional fields with a disclosure | Record summary with explicit detail link and accessible actions. Keep an equivalent table for true comparison |
| Filters | Chips and toolbar | Wrap with active count | Full-height filter sheet with Apply, Reset and Cancel |
| Detail | Side pane alongside list | Modal drawer | Independent page with a return path |
| Wizard | Step rail, form and compact summary | Horizontal numbered progress | “Step 2 of 4 · Audience”, one column and keyboard-safe navigation |
| Chart | Full ticks and direct labels | Reduce ticks and give details their own line | Tap to inspect, View as table and editable date range |
| Menus | Aligned to trigger | Flip to stay visible | Reachable list or sheet with a close control |

**Access baseline.** Follow the supplied WCAG 2.2 AA design baseline. Test at 320 CSS px width and with text enlarged to 200%. Check reflow at 400% browser zoom on a 1280 CSS px desktop viewport. A necessary two-dimensional plot or data table can own its scrolling region. Prevent whole-page horizontal overflow for ordinary content.

- Provide a skip link, one main heading, named navigation and landmark regions, logical source order and a visible focus indicator that sticky controls never obscure. Check route, filter, pagination, drawer and dialog focus transitions individually.
- Maintain contrast of at least 4.5:1 for normal text and 3:1 for large text. Aim for 3:1 for essential marks, boundaries and focus indicators against adjacent surfaces. Use redundant shape, text and pattern in high contrast. Use the system’s 24 × 24 CSS px minimum target as a floor and prefer 44–48 for touch.
- Support keyboard, pointer and touch. Provide buttons for drag-only alternatives, including column ordering, date range selection, file upload and timeline rescheduling. Expose interaction hints through visible help. Avoid single-character shortcuts while editing.
- Test long names, empty avatars, right-to-left layout, mixed-direction IDs, text expansion of 30–40%, long currency strings, local date order and separate time zones. Use logical alignment and verify time direction in localized charts.
- Retain one useful focused element during an asynchronous update. Announce status, errors and settled results once. Reserve interruptive messages for urgent conditions. Do not announce every event, mouse movement or clock tick.

## U15. Shared feedback and failure patterns

| Situation | Message example | Next action and preserved context |
|---|---|---|
| First load | “Loading campaign results…” | Skeleton with final layout. Keep navigation usable |
| Refreshing | “Updating results for Dec 10–16…” | Keep the last confirmed scope visible until replacement |
| First-use empty | “No projects yet.” | Offer Create project or authorized guidance |
| No matches | “No leads match these filters.” | Edit or clear filters without losing the saved view |
| Partial data | “Source breakdown is unavailable.” | Retry only the affected panel. Mark impacted totals |
| Stale | “Last updated 14:32 UTC. Some changes may be missing.” | Refresh and maintain the last safe snapshot |
| Validation | “Choose a delivery time in the future.” | Link to the field and preserve the rest of the form |
| Permission blocked | “You can view this project. Editing requires an editor.” | Return to detail or request access where supported |
| Session expired | “Sign in again to return to your draft.” | Hide protected content and recover through Part II |
| Conflict | “Alex updated the schedule while you were editing.” | Compare versions before choosing what to retain |
| Temporary limit | “Please wait before trying again.” | Only show a retry time when it is known |
| Unknown submission | “We couldn’t confirm the schedule.” | Check status before another attempt |
| Job running | “Import in progress. You can leave this page.” | Provide an activity link and notify on completion |
| Partial success | “416 archived. 2 need attention.” | Display reasons, show failed rows and offer scoped retry |
| Missing item | “This record is no longer available.” | Restore a permitted list without disclosing hidden details |
| Unrecoverable page error | “We couldn’t load this view.” | Retry, safe home and a copyable support reference |

Maintain stable geometry while panels load. A success message must correspond to an acknowledged outcome. When actions block one another, explain why. Reserve full-screen errors for a true page-level problem. Never expose raw exceptions or use a transient toast as the only way to recover.

## U16. Imports, exports, timelines and deeper workflows

### Import and export

1. **Choose file** · State accepted types and actual limits. Provide a template and browse alternative. Show per-file upload, inspection, cancel and failure states.
2. **Map fields** · Pair each source column with a destination, required marker, sample and explicit Ignore option. Prevent accidental duplicate mappings. Keep sample values appropriate for the user’s permissions.
3. **Validate** · Show a dry-run summary and row-level reasons with a downloadable correction report where allowed. The sample contains 250 rows, 238 valid, 8 invalid and 4 duplicates. State whether the product permits a partial import.
4. **Review and commit** · For a partial import, show **Import 238 leads** and explain the 12 skipped rows. If all rows must pass, replace it with **Fix 12 rows**. Never imply records have changed during preview.
5. **Track** · Distinguish uploaded, validated, queued, running and complete. Announce actual results. Provide a return route to the new or affected records. A job can still fail after a valid preview.

**Export** names scope before execution. Offer current page, selected records or all matching with the exact count when known. Show format, included fields, active filters, zone and units. Exclude hidden or restricted fields by default and prevent inclusion of unauthorized fields. Explain whether the export captures the current snapshot or the latest data. Large exports move to a job with progress, a permitted download and an expiry state.

### Timeline and project detail

A project page joins **Overview**, **Timeline**, **Tasks** and **Activity**. The visible interval, time zone, owner, dependencies, milestone and status must remain legible. Use a D3 time scale and band tracks. Distinguish planned, completed, blocked and milestone states with text or shapes. Show a task list with equivalent dates. Selecting a bar opens the same task as the list.

**Example** · Design is complete. Review is blocked by approval. Launch depends on Review. Editing a start date previews affected dates and explains the blocking dependency. Do not silently shift dependent tasks. Give a keyboard-operable date editor beside any drag gesture. A stale task opens conflict review. If launch requires another user’s approval, show the owner and current state.

## U17. React surface map for design handoff

The existing references supply naming and integration context. Confirm which proposed screens are available in each project.

| Reference surface | Design responsibility | Proposed addition when needed |
|---|---|---|
| `UserLayout` | Left navigation, utility bar, active scope, focus and mobile behavior | `AccountMenu`, `LanguageSelector`, `WorkspaceSwitcher`, `CommandPalette` |
| `DashboardHomePage` | KPI definitions, linked views, stale and partial states | `DashboardFilterBar`, `ChartFrame`, `MetricDefinition` |
| `FunnelAnalyticsPage`, `FunnelConversionD3Chart` | Cohort, stage counts and linked record list | `ChartInspector`, accessible table and range alternative |
| `LeadsListPage`, `LeadsPaginationBar`, `LeadDetailPage`, `LeadStageModal` | Search, sort, selection, paging, detail and stage editing | `BulkActionBar`, `SelectionReview`, `LeadEditor` |
| `CampaignsListPage`, `CampaignDetailPage`, `CampaignPerformanceD3Chart`, `CampaignFilterModal` | Performance, filters, record-level drill-through | `CampaignWizardPage`, `DraftStatus`, `ChangeReview` |
| `ProjectsListPage`, `ProjectDetailPage`, `ProjectTimelineD3Chart`, `LaunchProjectModal` | Milestones, dependencies and launch decision | `TaskInspector`, accessible schedule editor |
| `ProfileSettingsPage`, `NotificationsPage`, `WorkspaceActivityPage` | Preferences, devices, unread state and permitted history | `LiveStatus`, `PendingUpdates`, `JobDetails` |
| `PaginationBar`, `CursorPager`, `PageSizeSelector` | Range, boundary, pending and back behavior | Shared accessible page status and invalid-position recovery |

Use the project’s semantic brand and chart tokens, shared accessible primitives, TanStack Table conventions and Motion behavior. Per-page resources include `dashboard-home_en.json`, `profile-settings_en.json`, `leads-list_en.json` and `campaign-detail_en.json`. A proposed wizard uses `campaign-wizard_en.json`. Localize visible copy, aria labels, summaries, tooltips, error states, dates and plurals together. Keep content decisions distinct from technical transport logic.

### State ownership from the user's perspective

| State | Expected lifetime | What invalidates it |
|---|---|---|
| Active tab, safe filters, sort, range, page or approved position | Reload, Back and eligible shared links | Invalid or inaccessible scope |
| Sidebar preference, density, appearance, language | Personal preference, scoped where appropriate | Explicit reset or incompatible workspace policy |
| Selection, expanded rows, open popovers and hover | Active task only | Scope change, explicit dismissal or lost access |
| Saved draft | Same authorized owner and workspace until its real expiry | Completion, discard, expiry or revoked access |
| Live watermark, pending count and last update | Current authorized feed and its filters | Scope change, invalidated position or sign-out |
| Credentials, verification codes and confidential entries | The relevant private interaction only | Never include these in shared view state |

**Example shareable state** · `/app/leads?source=organic&from=2026-12-10&to=2026-12-16&zone=UTC&sortBy=createdAt&sortDir=desc&page=2&pageSize=10`. This is an illustrative route. Restore supported public view parameters only. A shared link grants no access.

## U18. Review scenarios and definition of done

Run each case against the implemented surface. Record **Pass**, **Needs work**, **Not run** or **Not applicable** with a reason, variant, viewport, input method and observed result. These are acceptance scenarios for future implementation.

| ID | Exercise | Observable outcome |
|---|---|---|
| W01 | Follow an authorized deep link through login and MFA | The user resumes the intended record once |
| W02 | Change workspace while results are arriving | No prior rows, search hits, selections or late events appear in the new workspace |
| W03 | Collapse the left navigation and open the bottom account menu | Every destination and sign-out stay reachable by keyboard |
| W04 | Open the top-right menu at a small viewport and zoom in | All options remain visible or scrollable and Escape restores focus |
| W05 | Change language at step 3 with a typed amount and date | The draft, money meaning, selected instant and step survive |
| W06 | Search rapidly, then open a result and go Back | Only the latest response appears and the original context returns |
| W07 | Open an unread notification whose record is unavailable | The center gives a useful fallback and correct read state |
| W08 | Cross-filter Organic, inspect Dec 16 and open records | 420 becomes 168. Dec 16 opens 34 matching leads for the fixed example |
| W09 | Compare the chart, accessible table and download | Values, zone, rounding rules, missing observations and scope agree |
| W10 | Inspect a chart with keyboard, touch and high contrast | Each datum and equivalent action is reachable without hover or color |
| W11 | Pause the feed, insert 12 events, disconnect and reconnect | The inspected record remains stable and the display stays paused |
| W12 | Receive duplicate, stale and out-of-order messages | No duplicate rows or double counts. Gaps get a reconciliation state |
| W13 | Lose access while paused or editing | Protected content disappears and the user sees the right recovery |
| W14 | Change from 10 to 25 rows and filter to 168 | Page resets, then page 7 shows 151–168 |
| W15 | Navigate a cursor list, expire the cursor and return | No false total or jump. Return to latest is available |
| W16 | Delete the final item on the final page during a slow refresh | The last valid page returns with a clear announcement |
| W17 | Select all matches, exclude two and archive with two failures | The review names 418. The result identifies 416 successes and two failures |
| W18 | Edit in a drawer, open an unsaved-changes decision and cancel | Edits survive. Closing restores the correct originating control |
| W19 | Submit a long form with several invalid sections | Linked summary, inline errors and retained valid fields support correction |
| W20 | Change channel after completing the wizard | Dependent fields require review and hidden branch values stay excluded |
| W21 | Resume a draft after sign-in with a newer server version | Differences are visible and no automatic overwrite occurs |
| W22 | Change the audience between review and commit | Updated recipient count requires explicit re-review |
| W23 | Interrupt the final schedule request, refresh and return | Check status resolves uncertainty without repeating the action |
| W24 | Validate 250 import rows with 12 exceptions | The review clearly states the allowed count and how to fix exceptions |
| W25 | Export filtered records with restricted columns | The review and result honor access, field scope and snapshot rules |
| W26 | Reschedule a blocked task without a pointer | Equivalent date controls expose dependencies before commitment |
| W27 | Open the dashboard with one failing panel and one slow panel | Available reports remain usable. Each affected panel has its own status |
| W28 | Exercise 320, 390, 768, 1024 and 1440 CSS px, zoom, text expansion and reduced motion | No lost actions, focus, labels or mandatory context |
| W29 | Switch to a viewer role and revisit a saved editor view | Readable content remains and restricted controls follow actual permissions |
| W30 | Disconnect a paired app and sign out of the browser separately | Each action reports its own scope and leaves the other state accurate |

### Handoff checklist

- [ ] Each entry includes destination, identity, return route, permission, empty state and recovery.
- [ ] Wide, intermediate and narrow layouts show primary action, account, language, search and help.
- [ ] Dashboard fixtures reconcile across measures, plot, labels, filtered records and alternatives.
- [ ] Stream, pause, reconnect, stale and unknown outcomes remain distinct.
- [ ] Every table defines pagination mode, selection scope, sorting, columns, export and error recovery.
- [ ] Each overlay defines focus entry, dismissal, dirty-state handling and return.
- [ ] Forms and wizards cover branch changes, saved state, re-entry, conflicts and final results.
- [ ] Review keyboard, touch, screen reader, contrast, zoom, locale changes and slow connections.
- [ ] Attach observed test evidence separately and identify unsupported product capabilities.

### Reusable design brief

> Design the signed-in React workspace for **[product]** and **[role]**. The user begins at **[entry]**, works in **[workspace]** and must finish **[decision or task]**. Use shell **[A, B or C]** and one account menu at **[bottom left or top right]**. Keep all sample interface copy in English.
>
> Show search, language, notifications, an accessible D3 dashboard, SSE status and recovery, a filtered paginated record list, detail, editing, a confirmation and a multi-step workflow. Follow one record and one metric through every transition. Supply meaningful data alternatives, keyboard behavior, narrow layouts, permission changes, interruptions, saved drafts and return paths. Mark fictional values, proposed surfaces and unverified capabilities. Reuse the auth journeys in Part II.

### References for the workspace

The supplied UI/UX base informs navigation, density, form behavior, table conventions, data visualization, localization and accessibility. The two front-end references supply React surface names, D3 ownership, Motion and pagination conventions.

- [D3 line generator](https://d3js.org/d3-shape/line) · Path geometry and gaps in observations.
- [MDN · Using server-sent events](https://developer.mozilla.org/en-US/docs/Web/API/Server-sent_events/Using_server-sent_events) · Event delivery and reconnection behavior.
- [W3C · Multi-page forms](https://www.w3.org/WAI/tutorials/forms/multi-page/) and [complex images](https://www.w3.org/WAI/tutorials/images/complex/) · Progress, reviewing information and accessible chart alternatives.
- [WAI-ARIA menu button](https://www.w3.org/WAI/ARIA/apg/patterns/menu-button/), [combobox](https://www.w3.org/WAI/ARIA/apg/patterns/combobox/) and [grid](https://www.w3.org/WAI/ARIA/apg/patterns/grid/) · Keyboard and focus behavior.
- [WCAG 2.2](https://www.w3.org/TR/WCAG22/) · Accessibility review baseline.

---

# Part II · Authentication, account recovery and device pairing

The section numbers below retain the access playbook’s original numbering. The edited page references point to the combined visual guide. Return to Part I U01 for the first screen after sign-in.


**Scope** · Public account access, recovery, verification, device pairing, session interruption and exit. This part is a cross-reference, not a repeat: the complete auth-UI contract lives in `PLAYBOOK_AUTH_UI_UX-codex.md` — same rules, same section numbering, same acceptance checks. Read every “Part II §N” in this play as §N of that playbook. What Part II adds here is the mapping below and the handoffs from the signed-in workspace named in Part I.

| Journey | AUTH_UI_UX sections | Visual guide pages |
|---|---|---|
| Compare desktop and mobile sign-in layouts | §§1–5 | 27–29 |
| Create an account or reset a password | §§5 and 7 | 30–32 |
| Return from Google, verify an email or complete MFA | §§6, 8 and 10 | 33–36 |
| Enter the pairing URL and code, review the device and resolve errors | §9 | 37–43 |
| Resume a session, sign out or disconnect a device | §11 | 44 |

The removed content maps to `PLAYBOOK_AUTH_UI_UX-codex.md` in the numbering Part II uses throughout this play:

- **§§1–4** · Presentation variants, entry and return design, interface composition and the page/modal interaction contract.
- **§5** · Login and registration, including field behavior.
- **§6** · Email verification and token validation.
- **§7** · Forgot password and reset.
- **§8** · Google authentication.
- **§9** · Device pairing by URL and code.
- **§10** · MFA and alternate access.
- **§11** · Session interruption, logout and device management.
- **§§12–13** · State and content standards; responsive design, accessibility and localization.
- **§§14–15** · React surface map; acceptance tests and handoff.
- **§16** · Design references.
