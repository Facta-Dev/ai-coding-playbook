---
id: ADMIN_UI_UX
version: 1.0.0
status: draft
last_reviewed: 2026-12-27
review_cadence_days: 30
owner: design-system + frontend + accessibility
depends_on: [UI_UX, USER_AUTH_UI_UX]
---

# React web UI/UX playbook · Administrator console

<!-- Generated from PLAYBOOK_ADMIN_UI_UX.md by generate-playbooks-codex.py. -->

> **Codex CLI** · [Catalog](../README-codex.md) · [Shared source](../../PLAYBOOK_ADMIN_UI_UX.md)
>
> Use `codex-ollama` or `codex-openai`. Route `src/**/admin/**` through `$recon` and record the applicable checks in `$spec-verify`.

## Parts

This playbook is split so each file stays navigable. Sections keep
their original numbers; a reference to a section not in this file lives in a
sibling part.

| Part | File | Covers |
|---|---|---|
| 1 | [`PLAYBOOK_ADMIN_UI_UX-codex.md`](PLAYBOOK_ADMIN_UI_UX-codex.md) | How to use this edition … A10. Access · PDF 7–10 |
| 2 | [`PLAYBOOK_ADMIN_UI_UX_PART2-codex.md`](PLAYBOOK_ADMIN_UI_UX_PART2-codex.md) | A11. Usage & billing · PDF 11–14 … A20. Who can see, edit and approve |
| 3 | [`PLAYBOOK_ADMIN_UI_UX_PART3-codex.md`](PLAYBOOK_ADMIN_UI_UX_PART3-codex.md) | A21. Authentication and return paths … Reference material |


**Every module and every subsection is a working dashboard.** An administrator should be able to see what changed, find the affected records, inspect one, make an authorized change and verify the result without losing the original question.

A concrete test is to open **Tenants → Overview → Members**, choose **Flagged**, inspect **Rowan Lee** and select **Suspend access**. The review identifies the North Studio membership. After confirmation, the Flagged count falls from five to four. The other memberships and the historical chart stay intact. **Changes** explains who did what and why.

This playbook covers product design and interaction for React web. It extends the signed-in user experience with a left accordion, nested dashboards, scoped actions and review controls. The five modules, fifteen subsections, example permissions and transitions form a proposed reference model. Map them to the product's actual entities and permitted actions. Use the same requirements for every new module.

## How to use this edition

| Your task | Read | Visual guide |
|---|---|---|
| Choose the shell, navigation and account location | A01–A04 | 2–3, 33–37 |
| Decide what belongs on a dashboard and how its charts behave | A05–A07 | 2–22, 32 |
| Specify the five modules and fifteen subsections | A08–A13 | 3–22 |
| Inspect, filter, paginate or edit a record | A14–A16 | 5, 16, 22–24 |
| Design a state transition or a bulk review | A17–A19 | 25–31 |
| Handle permissions, sign-in, pairing and interruption | A20–A21 | 30–31, 35, 38 |
| Adapt the design, write feedback and hand off to React | A22–A24 | 32–38 |
| Add a module and run acceptance tests | A25–A26 | 1–38 |

**Three ways to review the same experience**

- **PLAYBOOK_ADMIN_UI_UX-codex.md** defines what to build. A requirement applies to all relevant routes. A default is an adjustable design choice. Conditional actions depend on product support and permission.
- **ADMIN_UI_UX_VISUAL_GUIDE.pdf** contains 38 linked, fixed examples. Start on page 1. Use the module and subsection links to compare layouts. Pages 23–28 follow one record. The footer returns to the index. Page changes illustrate states and do not save edits.
- **ADMIN_UI_UX_INTERACTIVE_GUIDE.html** opens offline in a modern browser. It uses fictional data, D3 and local controls to exercise the hierarchy and one priority action per subsection. Try **Guide & controls**, **Viewer**, **Live**, **Simulate conflict** and **Changes**. Only use fictional notes. Reload resets the example. This standalone HTML demonstration uses plain JavaScript. The implementation target for the product is React.

The examples use the Pliego name, UTC and an illustrative December 18, 2026 snapshot. The HTML has a global view plus three selectable tenant examples and two English regions. It previews role behavior and simulates event notifications. Production sign-in, real permissions, actual event streams, full localization, external notifications, persistent storage and service operations are outside the demo. All interface copy here is in English.

# Part I · Navigation and situational awareness

## A01. The minimum on every route

| Level | What the administrator needs to know | Required surface | Next action |
|---|---|---|---|
| Admin overview | Where should I start? | Current scope and time, priority count, total records, section count, historical signals, current priority by module, module summary table | Open a module or its largest permitted queue |
| Module overview | Which part of this module needs work? | Module question, scoped KPIs, trend, priority by subsection, direct link to every permitted subsection and a summary table with the rule behind each count | Open any subsection, including one with zero priority |
| Subsection | Which records explain the signal? | Current counts, history, status distribution, written interpretation, filterable records, pagination and a path to inspect and act | Filter by status, inspect a row, edit details or launch the named review |
| Record | What is true for this exact object? | Identifier, tenant, state, version or updated time, owner, evidence, dependencies, activity and permitted actions | Change editable details or review a transition |
| Multi-step modal | Who or what changes, and with what impact? | Targets, source and proposed state, reason, consequences, exclusions, acknowledgement where warranted and a final review | Commit once, go back or cancel |
| Result | Did it happen? | Confirmed, queued, partly applied, rejected, unknown or failed outcome, reference and timestamp | Inspect history, revisit the record or return to the filtered list |

**Keep the data close to the action.** Put the two charts above the table on initial entry. Include a **Skip to records** link before them and **Back to insights** beside the table controls. As the chart area scrolls away on a long list, keep a compact summary with the current scope, priority, change since comparison if meaningful, last update and **Show charts**. On a wide display an optional pinned chart panel can stay alongside the table. Never squeeze a chart below a readable size.

Keep the underlying screen mounted during detail and review. A wide, nonblocking inspector can leave charts available. A modal must isolate interaction. Bring the relevant facts and consequences into the modal so the administrator can finish without clicking through the backdrop. Closing it restores the previous comparison, table position and selection where still valid.

**No dead destinations.** A subsection with no records still has an identifiable page, information about coverage, its permitted tasks and a route back. An inaccessible subsection contributes no counts, chart segments, result snippets or links. The product must make an honest distinction between empty data, unavailable data and restricted access.

## A02. Left accordion and upper navigation

### Default desktop shell

Use a persistent left column for the workspace identity, **Admin** marker, **Overview**, the module accordion, help and the account control. The header holds tenant scope, **Search admin**, current access, language, notifications and display settings. Below it, use breadcrumbs, one page title, a short question, a freshness control and **Changes**. The sidebar scrolls independently. Keep the top-level overview easy to find.

| Component | Behavior | Detail to check |
|---|---|---|
| Admin overview | A normal link to the administrator home | It is distinct from each module's Overview link |
| Module header | One full-width button with icon, name, scoped priority count and chevron | Activation expands or collapses only. It cannot navigate or submit |
| Expanded contents | **Overview** first, followed by each visible subsection in stable order | Use independent links. Name repeated links accessibly, for example “Tenants overview” |
| Current destination | Mark the exact link with the current-page state and highlight the parent | A manually collapsed parent still indicates which branch contains the current page |
| Priority badge | Read “5 priority records” with its module or subsection | Keep a confirmed zero. Use a distinct pending or unavailable indicator for missing counts |
| Deep link | Resolve access before drawing the destination, expand the matching parent and reveal the selected item | Reload, browser Back, notifications and global search follow the same rule |
| Long label | Wrap or widen the navigation column, keeping the count aligned | A tooltip can supplement the visible label. It cannot be the only way to understand it |

**Accordion mechanics.** Default to one open branch for the five-module layout. Opening Operations while reading Members should leave the Members screen unchanged until a link is chosen. A product with many frequently compared modules may offer multiple expansion as a saved preference. Changing the route reopens its branch. On mobile, the same hierarchy lives in a dismissible navigation drawer.

Use a labeled navigation landmark. Place each disclosure button in a heading with an appropriate level, connect it to its panel using `aria-controls` and expose `aria-expanded`. Remove collapsed links from the tab order. Enter and Space toggle buttons. Tab visits visible controls. Enter follows a link. Use `aria-current="page"` on the selected navigation link. Keep link behavior such as opening in another tab. Escape closes a mobile drawer and returns to the opener. Avoid application-menu roles on ordinary site navigation.

### Navigation and return rules

- From a module chart, card, summary row or accordion link, resolve the same subsection and tenant context. A link labeled **Members** opens the whole section. **View 5 flagged members** opens the named filter. Distinguish these destinations in the label.
- Preserve compatible date, time zone and environment when drilling down. Explain any scope reset. A seven-day signal range must never silently turn into a filter for current membership creation dates.
- Close an inspector back to the triggering row. If its status changed and it no longer matches, focus the nearest surviving row or the results heading and announce the departure. Keep a **View record** link if permitted.
- A shared link may contain safe route identifiers and approved filter keys. Re-evaluate the recipient's access. Keep reasons, notes, secrets, sensitive search terms and selected bulk targets out of links. Returning to a review link never executes a change.

## A03. Tenant, identity, search and language

**Scope is visible before every decision.** Use the exact tenant name where possible. If an actor can see only one tenant, replace the scope dropdown with a readable name. Label a multiple-tenant view **All permitted tenants** when “All tenants” could imply wider coverage. Display environment explicitly if the product has several. Include tenant and environment in consequential reviews and export summaries.

| User intent | Interaction | Exit and recovery |
|---|---|---|
| Switch tenant | Search permitted names with distinguishing IDs. Preview the destination and any affected draft | Resolve unsaved work first. Clear selections, rows, counts, exports, old alerts and stale subscriptions. Reopen the same permitted section or its nearest safe parent |
| Search admin | Button and Ctrl/⌘ K. Group modules, subsections and permitted records. Show entity type, tenant and short ID beside ambiguous names | Arrow keys or Tab navigate, Enter opens, Escape restores focus. Provide **See all results** for long lists. Ignore late results from older queries |
| Search a table | Label it **Find a record** and show matching rows within the current subsection | Clearing local search keeps the tenant, period and status. **Clear all table filters** resets the local restrictions |
| Review notifications | Show severity, time, source, tenant and destination. Group repeats | Read status belongs to the notification. Acknowledging an alert is a separate reviewed operation |
| Get help | Offer chart definitions, relevant keyboard shortcuts and context-aware help | Returning preserves the draft. Include a safe reference when contacting support |
| Change language | List supported languages by their own names with region if needed. Indicate the current selection in text | Keep the route, IDs, scroll, draft and current wizard step. Format values again. Preserve the exact instant and the user's original input |
| Change appearance | System, light and dark. Offer comfortable and compact table density where appropriate | Preserve all data state. Check chart legends, selected rows, focus, disabled controls and alerts in each scheme |

### Account placement variants

**A · Bottom left.** Pin avatar, display name, active role and upward chevron below the scrolling accordion. Open the popover above the trigger. This works well for long sessions with frequent scope checks.

**B · Top right.** Keep the accordion on the left and place the single account trigger after notifications. Align the popover with the right edge. Use this variant for narrower layouts and when the sidebar needs more height. On mobile put the account in the header so it remains accessible with the drawer closed.

The account dropdown starts with identity and scope. Group **Profile**, **Preferences**, **Language and region**, **Notifications**, **Security and sessions**, **Connected devices**, **My changes**, **Switch workspace** when allowed, **Go to user workspace** and **Sign out**. Use one placement at a time per visible shell. Dismiss on Escape or outside click, return focus and close before opening another surface. The example role switch is for comparing designs only. In the product it becomes a read-only role label or an authorized context switch.

## A04. A working session from start to finish

1. **Arrive.** After authentication, restore an authorized deep link or the admin overview. Make the current person, administrative context, tenant and last known snapshot clear before offering actions.
2. **Prioritize.** Read the overview's largest queue and the time series. In this example Operations has 16 priority records, including seven failed jobs. This identifies a place to investigate. It supplies no cause by itself.
3. **Inspect.** Follow Operations → Jobs. Choose **Failed**. Compare attempts, last result, tenant and whether work might already have been retried. Inspect a record without losing the failed-job filter.
4. **Act.** Use **Queue retry** on one eligible job or review a selection. Confirm the count and exclusions. Show **Retry queued** while completion is pending.
5. **Verify.** The active Failed queue changes after confirmation. The previous failure remains in history. The next job outcome arrives separately. Offer **View attempt** and **Back to failed jobs**.
6. **Leave.** Preserve safe view preferences by person and tenant. Discard cross-account selections and protected data on sign-out. Explain the status of any work already submitted.

## A05. Dashboard anatomy and meaning

### First screen

Use the same order at all three levels so administrators can learn it once. On desktop aim to show the question, three values, both chart titles and the next route without scrolling. For dense views, reduce decoration and repeated framing before reducing legibility.

1. **Context.** Breadcrumb, page title, tenant, environment if relevant, time zone, freshness, reporting period and a single sentence naming the decision.
2. **Current snapshot.** Priority records and their share, total in scope, and one useful comparison. Home shows the number of sections, a module shows its child count and a leaf can show a meaningful second status. If nothing is measured, display “No data” with the cause.
3. **Evidence.** A historical chart on the left and a current breakdown on the right. Attach a time range, unit, short interpretation, data alternative and action to each. The written sentence must still explain the screen without any color.
4. **Routes.** On module pages, link every permitted subsection by name with a compact count. Repeat it in the summary table so keyboard and screen reader users can navigate without a chart. Keep these links for zero values.
5. **Records and work.** Home and module tables compare the next level. Each subsection shows actual records. Include a paginator whenever more results exist than fit on the chosen page.
6. **Feedback.** A confirmed mutation updates current metrics, the distribution, relevant table, parent badges and history together. Label pending work explicitly. Return to the question the administrator was answering.

### Interpret the sample correctly

| Measure | Definition | Initial global example | After suspending MEM-201 |
|---|---|---:|---:|
| Total records | Sum of distinct records within each subsection. Different entity types can refer to the same person | 180 | 180 |
| Priority records | Records that meet their section's current follow-up rule, counted once per section record | 61 | 60 |
| Priority share | Priority divided by total records for the same visible scope. Round only for display | 33.9% | 33.3% |
| Review signals | Historical events recorded from Dec 11 through Dec 17 UTC, including repeats | 420 | 420 |
| Tenants priority | Pending tenants, flagged memberships and quotas near the limit | 12 | 11 |
| Members priority | Flagged memberships | 5 | 4 |
| Members suspended | Memberships currently suspended | 1 | 2 |

**Explain the denominator.** The example prioritizes administrative records. It cannot tell us the number of unique people, the risk of an outage or the share of revenue affected. A dashboard aggregating unlike units must either label the common counting unit or give each measure its own chart. Never combine currencies or average ratios without a documented conversion or weighting method.

**Make comparison fair.** If a previous complete period is available, show its dates and compare the same population and time zone. Show interval changes in percentage points for rates. When a prior value is zero, show the absolute change and “No prior baseline.” Mark an incomplete day or use the same elapsed interval. The demo uses a fixed seven-day series with no previous-period claim.

**Tell the administrator what to check next.** At overview level use “Operations has 16 priority records. Seven are failed jobs.” At subsection level use “Five of twelve memberships are flagged. Review the tenant and role before suspending access.” Avoid claiming a cause from co-occurring signals. For tied peaks, name all tied periods or say “First peak” if space is tight.

## A06. D3 charts that lead to records

| Question | Default encoding | Interaction and equivalent control |
|---|---|---|
| How did volume change? | Time series with ordered dates, explicit intervals and unit. Columns for discrete counts, line for continuity | **View data** opens dates and values with a total. **View events for this day** is available only if those individual events can be retrieved |
| Where is the queue largest? | Horizontal bars starting at zero, direct names and counts in the same order as the menu | Each module or section is a real target. The summary table provides the same destinations |
| Which status explains this list? | One labeled bar per state, including confirmed zeros | Choose **Flagged** to apply the same table filter as the dropdown. A second activation clears it. Announce the matching count |
| How close is a resource to its limit? | Used and allowed in native units, reference line at the configured threshold and a separate over-limit treatment | Show exact usage, allowance, reset date and any pending request. Offer **View resources near limit** |
| Which category has changed most? | Aligned small charts or current and previous bars with matched units and domains | Include both absolute numbers, period labels, difference and an exact-values table |
| How long has work been waiting? | Ordered age buckets with explicit, nonoverlapping boundaries | Show oldest waiting item and a link to that bucket. Mark unknown timestamps separately |

**Chart scope and table scope.** Tenant and environment change all regions. The date selector governs historical panels unless a snapshot date is explicitly supported. Local search, status, pagination and text sorting narrow the worklist. They leave the full current distribution available for comparison. Show “4 matching · 12 in scope” when both appear. If the user chooses a historical event, label the resulting list **Events** and show the record's current state separately.

**Example test.** In Members select Flagged, then search for Rowan. The list contains one row and the chart still shows five flagged memberships. Clearing search returns five. Confirming the suspension with only Flagged applied leaves four. The historical series still sums to 21 review signals. Where nothing matches, show the filter summary and a clear recovery.

**Geometry and behavior**

- Use D3 scales, tick generation and shapes with React managing the chart's SVG or an isolated rendering boundary. Recompute on container size, locale, period and scale changes. Give one layer ownership of each interactive element.
- Anchor counts and bars at zero. Keep comparable panels on matched scales. Label a truncated domain when a line needs detail. Avoid dual axes for unrelated units and avoid smoothing that suggests nonexistent extrema.
- Render missing samples as gaps. A true zero has a plotted zero and a readable label. For a single observation, show a point and its value. For identical values, pad the domain and say “No change.” If all values are absent, explain why and offer a retry.
- Pointer, focus and tap expose the same exact value. Keep a tooltip visible while it is being read, dismissible with Escape and clear of the datum. For dense series offer a single keyboard entry with arrow-key exploration and an adjacent link to the values.
- Pair every chart with a named figure, concise summary and accessible data or equivalent table. Use text and marker shape or pattern alongside color. Preserve labels when zoomed. Match the selected bar to the filter using both text and a visible selection state.
- If brushing or zoom is useful, include date fields, **Apply range** and **Reset range**. Provide a non-drag alternative. Keep the original period recoverable. Respect reduced motion and avoid redrawing a focused mark out from under the reader.

## A07. Live updates through server-sent events

The visible contract is **what is known, when it was confirmed and whether the displayed rows can change**. A connection indicator alone is insufficient. Pair the stream state with an “As of” time and a pending count. Distinguish the last confirmed snapshot, the last received event and the time an action was acknowledged.

| Phase | Show | What happens to the current task |
|---|---|---|
| Initial load | “Loading current status…” with reserved chart and row space | No fabricated zeros. Permit navigation to available destinations |
| Live | “Live · Updated 14:32 UTC” | Reconcile eligible updates. Avoid shifting a focused row, selected record, open menu or active chart exploration |
| Reading or selecting | “3 updates available” with **Review updates** | Buffer visible changes to order and membership. If current eligibility is affected, require a fresh review immediately |
| Paused by operator | “Display paused · 3 pending” with **Resume display** | Preserve the displayed snapshot. Pause concerns presentation. A changed action target still invalidates its previous review |
| Interrupted | “Reconnecting · Showing data from 14:32 UTC” | Keep the last good values with a stale label. Offer refresh. Allow safe inspection while a decision requiring current state waits |
| Reconnected | “Checking for missed updates…” | Reconcile changes, remove duplicates and obtain a current snapshot if continuity is uncertain. Keep a deliberate pause in effect |
| Partially available | “Jobs updated · Alerts unavailable” | Mark affected aggregates incomplete and show retry near the failure. Never count unavailable data as zero |
| Access lost | “Your access changed” | Immediately shield restricted information, stop prior-scope updates and route to permitted work |

**Ordering and duplicate delivery.** A change may reach the UI through both a response and a live event. Match its identity before adjusting counts. Ignore an older state for a newer record. If ordering cannot be established, refresh affected data and show a reconciliation state. Discard late events from a prior tenant, account, role or reporting context.

**Refresh without disorientation.** Keep a stable row key and retain focus. After applying a batch, report “3 records updated. 1 no longer matches.” Use a polite status region for a summary and reserve interruption for critical conflicts. A queued retry can later complete or fail. Its result has a separate timestamp and must remain inspectable. If the product uses manual refresh, show that choice honestly.

**Try the simulation.** Open **Live → Pause display → Add sample update → Simulate interruption → Reconnect**. The view remains paused. Choose **Resume display → Apply updates**. The example adds an activity entry and leaves record statuses unchanged.

# Part II · Screen catalog

## A08. The route and count model

Each of the following modules has its own Overview inside the accordion. Every child has the complete A01 layout, its own pair of charts, exact-value access, record table, inspector and a scoped multi-step action. The following cards add domain-specific content to that common structure. They are specifications for reusable layouts. The HTML keeps the shared review-signal chart for easy comparison across all sections.

| Module | Design question | Child priority queues | Current priority | Signals in week | PDF |
|---|---|---|---:|---:|---|
| Tenants | Where is tenant access or capacity at risk? | Directory 3 · Members 5 · Quotas 4 | 12 / 36 | 84 | 3–6 |
| Access | Which access decisions need review? | Role grants 3 · Invitations 6 · Sessions 2 | 11 / 36 | 84 | 7–10 |
| Usage & billing | What needs attention before the next billing cycle? | Usage meters 4 · Invoices 5 · Subscriptions 2 | 11 / 36 | 77 | 11–14 |
| Operations | Which service needs intervention first? | Jobs 7 · Integrations 3 · Alerts 6 | 16 / 36 | 91 | 15–18 |
| Governance | Which decisions are pending and what changed? | Policies 4 · Approvals 5 · Audit log 2 | 11 / 36 | 84 | 19–22 |

The stable hierarchy is **Admin overview → Module overview → Subsection → Record**. The sidebar may jump straight to a subsection. The interactive guide uses fragment names listed below so a screen can be reopened locally. Production route names can follow the host product. An administrator sees exactly the subset authorized for the current context.

Each subsection below starts with 12 records across the full sample. The four status values are a display vocabulary. They do not imply every state can be changed to every other state. The first state defines the sample priority queue, with the additional condition that a denied audit event still needs a case.

## A09. Tenants · PDF 3–6

**Where is tenant access or capacity at risk?** Compare onboarding progress, member access and capacity. Open the Directory when the tenant itself is the issue. Use Members for a person's relationship to one workspace. Use Quotas for a resource allocation.

**Overview** · `#tenants` · Directory changes affect an entire workspace. Membership reviews affect the named membership. Resource requests leave current limits in place.

### Directory · PDF 4 · `#directory`

**Review open onboarding checks.** Start with **Orchid Lab** (DIR-101). The priority queue starts with 3 of 12 records. The historical panel counts 28 signals during the example week.

**Charts.** Onboarding submissions by day. Break the current queue down by onboarding state. The example status breakdown reads Pending 3 · Active 7 · Suspended 1 · Needs info 1.

**Table.** Tenant, owner, plan, created date, checks outstanding, status, last change.

**Scope.** Inspect the verified owner, plan and incomplete checks. Edit the label or assignment where permitted. If prerequisites are missing, offer Request information and keep activation unavailable.

**Impact and review.** Pending → **Activate tenant** → Active. Activation enables the configured workspace. Verify the owner and plan.

**Verify.** Show activation time and the route to Members. Suspending a whole tenant is a separate high-impact decision with a preview of affected members, jobs and integrations.

### Members · PDF 5 · `#members`

**Check memberships awaiting review.** Start with **Rowan Lee** (MEM-201). The priority queue starts with 5 of 12 records. The historical panel counts 21 signals during the example week.

**Charts.** Membership flags by day. Show each current membership state and the share in Flagged. The example status breakdown reads Flagged 5 · Active 5 · Suspended 1 · Invited 1.

**Table.** Member, tenant, team, role, owner, status, last activity. Use the membership ID to distinguish repeated names.

**Scope.** Compare membership and account. Edit the assigned reviewer or add a note. Check critical ownership and prevent accidental loss of the last eligible administrator. Offer Transfer ownership when supported.

**Impact and review.** Flagged → **Suspend access** → Suspended. The member will lose access to this tenant. Other memberships stay unchanged.

**Verify.** Show the affected workspace and changed state. Restore access is a new permission-checked decision. Verify current eligibility and explicitly review any roles that would return.

### Quotas · PDF 6 · `#quotas`

**Find resources close to their allocation.** Start with **Storage** (QUO-301). The priority queue starts with 4 of 12 records. The historical panel counts 35 signals during the example week.

**Charts.** Usage versus allowance over time for one unit. Rank resources by current threshold state. The example status breakdown reads Near limit 4 · Within limit 6 · Review open 1 · At limit 1.

**Table.** Resource, tenant, used, allowance, percent used, reset time, owner, review state.

**Scope.** Inspect the usage window and the configured threshold. Ask for a proposed allowance, unit, duration and business reason. Surface any existing request before starting a second one.

**Impact and review.** Near limit → **Request increase** → Review open. This opens a capacity review. The current allowance remains in effect.

**Verify.** Link to the pending review and continue to show actual utilization. Refresh measured capacity only after the approved limit takes effect.

## A10. Access · PDF 7–10

**Which access decisions need a review?** Show grants approaching expiry, outstanding invitations and flagged sessions. Put account identity, tenant and resource side by side before any action.

**Overview** · `#access` · A role, invitation and session each describe a different kind of access. Revoking one must never imply that the other two disappeared.

### Role grants · PDF 8 · `#roles`

**Resolve time-limited access reviews.** Start with **Harper Cole** (ROL-401). The priority queue starts with 3 of 12 records. The historical panel counts 35 signals during the example week.

**Charts.** Grants due to expire by day. Show the current grant lifecycle by status. The example status breakdown reads Expiring 3 · Active 7 · Revoked 1 · Pending 1.

**Table.** Person, role, tenant, resource scope, expiry, grant source, status, reviewer.

**Scope.** Compare effective permissions before and after the change, including inherited access. Edit expiry or propose a replacement role in a separate review. Identify protected ownership or self-removal.

**Impact and review.** Expiring → **Revoke grant** → Revoked. Only the named grant is removed. Verify remaining access and ownership.

**Verify.** List the exact grant removed and any remaining access. Regranting requires a new grant with reviewed scope and expiry.

### Invitations · PDF 9 · `#invites`

**Review outstanding invitations.** Start with **Mia Cox** (INV-501). The priority queue starts with 6 of 12 records. The historical panel counts 21 signals during the example week.

**Charts.** Invitations sent and accepted by day, labeled separately. Show outstanding, accepted, canceled and expired invitations. The example status breakdown reads Pending 6 · Accepted 4 · Canceled 1 · Expired 1.

**Table.** Recipient, tenant, requested role, sender, sent date, expiry, status.

**Scope.** Inspect the recipient and invitation state. If the invitation was accepted during review, direct the operator to the membership. A resend shows whether the previous invitation remains usable.

**Impact and review.** Pending → **Cancel invitation** → Canceled. The outstanding invitation will stop working. Existing members keep access.

**Verify.** Confirm cancellation of this invitation only. Creating a replacement shows a new expiry and a preview of the new recipient and role.

### Sessions · PDF 10 · `#sessions`

**Inspect sessions marked for review.** Start with **Studio Mac** (SES-601). The priority queue starts with 2 of 12 records. The historical panel counts 28 signals during the example week.

**Charts.** Flagged session events over time. Show current session outcomes with a clear This device marker. The example status breakdown reads Flagged 2 · Active 8 · Ended 1 · Expired 1.

**Table.** Device, account, tenant, last active, approximate context if allowed, status, action.

**Scope.** Identify the exact device and last activity. Distinguish one session from all sessions. Warn before ending the current administrator session. Keep raw tokens and exact secrets out of the UI.

**Impact and review.** Flagged → **End session** → Ended. This browser session will end. The person can sign in again if eligible.

**Verify.** Show the confirmed end time. If the action ends this session, use the shared sign-in surface. Ending a session does not permanently suspend a membership.

---

> Continues in [`PLAYBOOK_ADMIN_UI_UX_PART2-codex.md`](PLAYBOOK_ADMIN_UI_UX_PART2-codex.md).
