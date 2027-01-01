---
id: ADMIN_UI_UX_PART2
version: 1.0.0
status: active
last_reviewed: 2026-12-27
review_cadence_days: 30
owner: design-system + frontend + accessibility
depends_on: [ADMIN_UI_UX]
---

# PLAYBOOK_ADMIN_UI_UX_PART2-codex.md — React web UI/UX playbook · Administrator console (part 2)

<!-- Generated from PLAYBOOK_ADMIN_UI_UX_PART2.md by generate-playbooks-codex.py. -->

> **Codex CLI** · [Catalog](../README-codex.md) · [Shared source](../../PLAYBOOK_ADMIN_UI_UX_PART2.md)
>
> Use `codex-ollama` or `codex-openai`. Route `src/**/admin/**` through `$recon` and record the applicable checks in `$spec-verify`.

> Part 2 of 3. Main entry: [`PLAYBOOK_ADMIN_UI_UX-codex.md`](PLAYBOOK_ADMIN_UI_UX-codex.md). Covers: A11. Usage & billing · PDF 11–14 … A20. Who can see, edit and approve.

## A11. Usage & billing · PDF 11–14

**What needs attention before the next billing cycle?** Show meter exceptions, overdue documents and proposed plan changes. Use counts at the module level. Display amounts by currency and report usage in the native unit of each meter.

**Overview** · `#billing` · Keep usage, payment and contract state separate. Opening a dispute or asking for review should never appear as a payment, refund or plan activation.

### Usage meters · PDF 12 · `#usage`

**Investigate unusual meter readings.** Start with **Compute hours** (USA-701). The priority queue starts with 4 of 12 records. The historical panel counts 28 signals during the example week.

**Charts.** Consumption over time against a labeled baseline in one unit. Show meter states and delayed readings. The example status breakdown reads Anomaly 4 · Normal 6 · In review 1 · Delayed 1.

**Table.** Meter, tenant, period, quantity, unit, variance, comparison basis, status, reviewer.

**Scope.** Check time zone, partial periods and late readings before opening review. Capture the suspected discrepancy and responsible reviewer. Keep historical readings read-only.

**Impact and review.** Anomaly → **Start review** → In review. A review is opened for this reading. Measured consumption stays unchanged.

**Verify.** Link the review to the reading and display its original value. Reconcile corrections as separate entries with references and timestamps.

### Invoices · PDF 13 · `#invoices`

**Prioritize overdue invoices.** Start with **INV-1428** (INV-801). The priority queue starts with 5 of 12 records. The historical panel counts 28 signals during the example week.

**Charts.** Invoice counts reaching their due date over time. Show status counts. Filter to one currency before plotting amounts. The example status breakdown reads Overdue 5 · Paid 5 · In dispute 1 · Open 1.

**Table.** Invoice number, tenant, issue and due dates, currency, amount, status, reviewer.

**Scope.** Show the invoice, supporting line items, prior disputes and current balance. Ask for a category and explanation. Check for a settled document or open dispute before submission.

**Impact and review.** Overdue → **Open dispute** → In dispute. The invoice is marked in dispute. This does not collect or return funds.

**Verify.** Show the dispute reference and its owner. Keep the original document, currency and amount visible. Future resolution is a distinct event.

### Subscriptions · PDF 14 · `#plans`

**Inspect changes awaiting a plan decision.** Start with **Annual 401** (PLA-901). The priority queue starts with 2 of 12 records. The historical panel counts 21 signals during the example week.

**Charts.** Upcoming effective dates by day. Show current subscription and pending-review states. The example status breakdown reads Change due 2 · Active 8 · Review open 1 · Paused 1.

**Table.** Subscription, tenant, plan, renewal date, proposed change, effective date, owner, status.

**Scope.** Compare current and proposed entitlements, limits and effective dates. Show a price preview only when confirmed. If an estimate is pending, say so and gate any binding change.

**Impact and review.** Change due → **Request plan review** → Review open. A plan review starts. No subscription or price changes at this step.

**Verify.** Keep the current plan visible until the change takes effect. Provide a link to the review, any pending scheduled change and available cancellation terms.

## A12. Operations · PDF 15–18

**Which service needs intervention first?** Compare failed work, degraded services and unacknowledged alerts. Offer links between related events using a run ID and a time window. Present possible relationships as evidence for investigation.

**Overview** · `#ops` · Separate an operator's decision, the execution of that decision and the health of the underlying service. Show each with its own time.

### Jobs · PDF 16 · `#jobs`

**Find failed runs and check retry eligibility.** Start with **Lead sync** (JOB-1001). The priority queue starts with 7 of 12 records. The historical panel counts 35 signals during the example week.

**Charts.** Failed runs by time bucket. Break down the latest run states. Show attempt count next to each retry decision. The example status breakdown reads Failed 7 · Completed 3 · Retry queued 1 · Running 1.

**Table.** Job, tenant, run ID, attempt, last result, started time, status, owner.

**Scope.** Read the latest result and any partial work. Check that another attempt is safe, that the job is eligible and that there is no active attempt. Offer evidence when retry is blocked.

**Impact and review.** Failed → **Queue retry** → Retry queued. One new attempt will be queued for each eligible job. Completion is a later event.

**Verify.** Show the new attempt as queued with its own reference. Report running, completed or failed separately. Keep the failed attempt visible in history.

### Integrations · PDF 17 · `#connectors`

**Inspect degraded connections.** Start with **CRM bridge** (CON-1101). The priority queue starts with 3 of 12 records. The historical panel counts 35 signals during the example week.

**Charts.** Connection errors or sync lag by interval. Compare current connection health and pause states. The example status breakdown reads Degraded 3 · Healthy 7 · Paused 1 · Connecting 1.

**Table.** Integration, tenant, direction, last successful sync, pending work, owner, state.

**Scope.** Describe which inbound or outbound tasks stop, what happens to in-flight work and who is affected. Allow owner edits. Keep credentials out of notes, snippets, history and exports.

**Impact and review.** Degraded → **Pause connection** → Paused. New synchronization stops for this connection. Existing tasks may finish.

**Verify.** Show the paused scope and outstanding work. A later Resume connection review previews any backlog and whether earlier items will be replayed.

### Alerts · PDF 18 · `#alerts`

**Acknowledge active service alerts.** Start with **Queue latency** (ALE-1201). The priority queue starts with 6 of 12 records. The historical panel counts 21 signals during the example week.

**Charts.** New alerts by severity over time. Show the current response states and oldest unacknowledged alert. The example status breakdown reads Open 6 · Resolved 4 · Acknowledged 1 · Muted 1.

**Table.** Alert, tenant, service, severity, first seen, last occurrence, assignee, status.

**Scope.** Identify the affected service, incident and any duplicate reports. Choose who will follow up. Offer time-bounded mute only when permitted, with an explicit end time.

**Impact and review.** Open → **Acknowledge alert** → Acknowledged. This assigns follow-up to the operator. The underlying issue may still be present.

**Verify.** Display the person who acknowledged the alert. Keep the service condition visible until separately resolved. Link repeated occurrences to the existing investigation.

## A13. Governance · PDF 19–22

**Which decisions are pending and what changed?** Link proposed policy versions to decisions and recorded events. Let reviewers see the version under review, the source of a request and the outcome together.

**Overview** · `#govern` · Separate draft, decision, effective policy and recorded event. An administrative follow-up can have its own owner, status and history while the source evidence remains intact.

### Policies · PDF 20 · `#policies`

**Review drafts before requesting publication.** Start with **Session duration** (POL-1301). The priority queue starts with 4 of 12 records. The historical panel counts 28 signals during the example week.

**Charts.** Policy revisions submitted by day. Show current publication and review stages by version. The example status breakdown reads Draft 4 · Published 6 · In review 1 · Retired 1.

**Table.** Policy, tenant or global scope, version, author, reviewer, effective date, status.

**Scope.** Compare a proposed version with the effective text. Edit a draft, identify who is affected and resolve validation issues. Changing the proposed text invalidates the old comparison.

**Impact and review.** Draft → **Submit for review** → In review. A review request is created. The current published version remains in force.

**Verify.** Show the submitted version and pending reviewer. Publication, scheduling or returning to a prior policy each requires its own review of the exact version.

### Approvals · PDF 21 · `#approvals`

**Check pending decisions against the reviewed version.** Start with **Policy update** (APP-1401). The priority queue starts with 5 of 12 records. The historical panel counts 28 signals during the example week.

**Charts.** Incoming decisions and waiting time. Break down pending and completed outcomes. The example status breakdown reads Pending 5 · Approved 5 · Rejected 1 · Expired 1.

**Table.** Request, requester, tenant, target version, requested change, due time, status.

**Scope.** Review the requested difference, relevant evidence and any independent-review rule. A changed or expired request must be reopened. For approval, provide a separate affirmative action and review.

**Impact and review.** Pending → **Reject request** → Rejected. The requested change will not go ahead. The requester receives the decision.

**Verify.** Show decision, reviewer, time and permitted explanation. Keep execution status separate from approval. A revised request gets a new review.

### Audit log · PDF 22 · `#audit`

**Inspect recorded outcomes and follow up separately.** Start with **Grant requested** (AUD-1501). The priority queue starts with 2 of 12 records. The historical panel counts 28 signals during the example week.

**Charts.** Recorded outcomes by time. Break down original event outcomes and show denials without a linked case separately. The example status breakdown reads Denied 2 · Succeeded 8 · Failed 1 · Deferred 1.

**Table.** Event ID, timestamp and zone, tenant, actor, action, target, outcome, linked case. Use Newer and Older for a moving log.

**Scope.** Inspect the source outcome and related evidence. If a case already exists, open it. Otherwise confirm the event, choose the follow-up owner and record the purpose. Original fields remain read-only.

**Impact and review.** Denied without a case → **Open review case** → Denied remains recorded · Case open. Create a separate case linked to this event. The original event is immutable.

**Verify.** Retain Denied in the event distribution. Add a case link and reduce the unassigned follow-up count. Edit, assign or close the case independently of its source event.

# Part III · From a row to a verified outcome

## A14. Tables, filtering and pagination

### Design the worklist

- Use a native table with a caption or accessible name. Use clear column headers, a real button or link for the record and separate controls for checkboxes and actions. Reserve an interactive grid for actual spreadsheet-like editing with a complete keyboard model.
- Put the identifying field and tenant first, relevant measure and status next, then owner, updated time and a compact action area. Dates show the zone. Align numbers by place value. Avoid a row of identical unlabeled ellipses.
- Keep one meaningful primary action for eligible rows. Put infrequent operations such as **Copy reference**, **View activity**, **Reassign** and conditional secondary actions in an accessible menu. Show **Inspect** on rows without a current transition.
- Use a compact toolbar with search, status, relevant filters, view options, export where allowed and a named creation action where supported. Keep selected filters visible and removable. A saved view contains safe filters, columns, density, sort and page size. Selections and reviews stay out of saved views.
- In a view with many columns, default to the fields needed for the decision. Offer a column chooser, reset and a pinned identity column while width allows. A sticky header must leave focused controls visible. Preserve access to every secondary field in the inspector.

### Choose a paginator deliberately

| Collection | Controls | Stable behavior |
|---|---|---|
| Three or five summary rows | Show the full summary with direct destinations | No disabled pager occupying space |
| Bounded list with a reliable total | “26–50 of 143” · Rows 25/50/100 · Previous, nearby page numbers, Next | Mark the current page. Disable impossible directions. Only show first or last if directly supported |
| Continuously growing event log | Newer, Older and **Return to latest** with a time anchor | Keep the current window stable while reading. Offer “12 newer events.” Omit invented totals and arbitrary page jumps |
| Large result with an unknown total | “Showing 25 records” and supported navigation directions | Make loading and end states explicit. Do not extrapolate page count from one batch |
| Compact demonstration | 5/10/25 rows over 12 sample records. Audit log uses Newer and Older | This illustrates the interaction locally. The production event log needs a stable cursor or equivalent snapshot behavior |

**Change rules.** New filters and sorts start at the first page. Changing page size may retain the first visible record when supported. Define a stable tie-breaker such as the record ID. If a mutation empties the last page, return to the closest valid page and announce it. Keep a failed-page retry beside the previous data, with explicit stale labeling. Ignore older responses that arrive after a new search.

**Status chart and filter are one selection.** Selecting a status marks the bar and updates the dropdown, result count and page. Editing the dropdown updates the chart selection. Searching further narrows the same result. A filter that changes the target population clears selection or asks for a new scope review. Sorting and paging preserve the exact selected IDs.

**Worked example.** Seven failed jobs with five rows per page produce pages of five and two. The page checkbox selects the five visible eligible jobs. **Select all 7 eligible matches** explicitly extends the set across both pages. The header has checked, unchecked and mixed states. The selection banner names the count, exclusions and clear action.

## A15. Inspectors, menus, drawers and dialogs

| Surface | Choose when | Entry, exit and focus |
|---|---|---|
| Popover | View controls, language, account, quick definitions | Open from a labeled button. Dismiss on Escape and outside click. Restore the trigger. Keep the list within the viewport |
| Row action menu | Several infrequent actions share one row | Give the trigger a record-specific name. Use a full keyboard menu pattern or simple disclosure buttons. Close before opening the chosen task |
| Nonmodal inspector | Comparing several records with a chart or table | Keep the list operable. Label the panel and provide keyboard movement between the list and details. Protect a dirty draft before switching |
| Modal drawer | Focused inspection or a short edit launched from a busy table | Put the record name first, move focus inside, isolate the background and return to the invoker. Keep one overlay active |
| Multi-step modal | A bounded decision with scope, impact and review | Replace inspector contents or close the inspector while preserving a return target. The dialog retains one title and one active step at a time |
| Dedicated page | Long policy differences, large imports, many dependent fields or multi-day work | Preserve a back link with the previous scope. Allow a safe draft where supported. Carry the same review contract to the final decision |
| Inline message or toast | Confirmation of a low-risk, reversible edit | Announce without stealing focus. Keep material outcomes available in history after a toast disappears |

### Record inspector

Lead with the name, short ID, tenant, state and last updated time. Include summary, decision-specific evidence, related objects, dependencies and chronological activity. Restrict sensitive values. Distinguish the person represented by the record, its assigned owner and the administrator using the console.

The footer exposes **Back to list**, **Edit details** and the named transition where permitted. On a read-only record show the explanation where the action would normally appear. Attach a follow-up action to immutable records when permitted. Provide a clear path back from related records without opening a tower of dialogs.

### Modal behavior

Use a visible title, close control and explicit Cancel or Back. Focus a heading when the content needs reading. For a short input, focus the first relevant field. Keep Tab and Shift+Tab inside a modal, make the background inert, handle Escape through the same unsaved-work rules and restore focus on exit. Avoid implicit destructive confirmation by Enter. Never place initial focus on a destructive final button.

Use one scrollable content area. Keep the title and footer available on long screens when space allows. Ensure the sticky footer, virtual keyboard and safe areas never hide validation or the focused field. If a task cannot remain readable within a modal at the current zoom, use a full-screen step or a routed page.

## A16. Edit details, create records and protect drafts

**Separate editable attributes from transitions.** Edit details changes fields such as the assigned owner, label or internal note. Change state through a named action with consequences. A generic status dropdown would hide prerequisites, permissions and downstream effects.

| Field pattern | Presentation | Error or review behavior |
|---|---|---|
| Display name | Persistent label, representative example and length guidance | Trim accidental surrounding spaces. Keep intentional characters. Show any conflict with a permitted identifying detail |
| Tenant or owner | Searchable permitted choices with name and disambiguating detail | If the choice is no longer eligible, retain a visible explanation and require a new choice. Freeze the tenant during a scoped edit |
| Role or entitlement | Plain-language capabilities and affected resource | Present effective access differences and elevated impact in a review. Keep inherited grants distinguishable |
| Amount or quota | Explicit currency or unit, period and current value | Validate range and format. Show current and proposed values in the same unit. Do not round silently |
| Date, time or schedule | Local display with explicit zone and a preview of the effective instant | Explain missing, ambiguous or past times. A zone change must not move the decision without confirmation |
| Reason or note | Clarify who can read it. Include required status, visible limit and relevant example | Reject blank required reasons. Keep entered text after validation. Do not ask for passwords, pairing codes or personal secrets |
| Attachment | Name, type, size, progress, cancel and retry | Show per-file failures. A pending or failed required upload prevents final review. Make approved evidence inspectable |

**Form lifecycle**

1. Load current values and show which fields can be changed. Use defaults for convenience only where they cannot confer access or establish consent.
2. Validate a touched field when its meaning is clear. Check dependent fields together. On failed submission, show a linked error summary for multiple issues or focus the single invalid field. Keep the rest of the form intact.
3. Enable a meaningful save after a change. While saving, keep the form and button visible with **Saving…** and prevent duplicate commits. On success, show the updated value in the inspector and record history. Leave the existing status untouched.
4. On failure, retain permitted edits and show how to proceed. For a changed version, compare original, current and proposed values. Do not overwrite newer work silently. Revalidate dependent inputs after resolving a conflict.
5. On close, route change or tenant switch with unsaved work, offer **Keep editing** and **Discard changes**. Offer **Save draft** only with a supported private draft. Keep drafts bound to the actor, scope, target and version. Disclose when a draft will expire.

**Create flow example.** Start **Invite member** with recipient, tenant and intended role. Check existing invitations and membership, then show the capabilities, expiry and destination. Finish with **Send invitation**. A successful send creates a pending invitation. It does not establish an accepted membership. If the address is already represented, offer the permitted existing record or a safe explanation.

## A17. The three-step decision modal

Every subsection must provide a multi-step path for its consequential administrative decision. Routine reversible text edits can stay short. The administrator must be able to explain which records will change, why, what will remain intact and how to confirm the result.

| Step | Required content | Validation and control |
|---|---|---|
| **1 · Scope** | Named action, entity and ID, tenant, starting state, intended outcome, count and exclusions. Collect a reason and any action-specific fields | Verify target eligibility, required input and allowed destination. **Continue to impact** |
| **2 · Impact** | Plain-language consequence, dependencies, unaffected scope, timing, notifications, reversibility and any required approver | Resolve blockers. Require a deliberate acknowledgement for material consequences. Leave it unchecked initially. **Review change** |
| **3 · Review** | Actor, precise targets, before and after, timing, reason, warnings, exclusions and links back to earlier steps | Recheck the reviewed version and eligibility. Use an explicit final verb, including the count for bulk work. **Suspend access** or **Queue 5 retries** |
| **Result** | Confirmed state or accurate intermediate outcome, time, reference, updated counts and links | Provide **View history**, **View record** or return to the worklist. A result is a receipt, outside the three numbered decisions |

**Step behavior.** Tell the user “Step 2 of 3 · Impact” in visible text and indicate the current step programmatically. Move focus to the step heading and keep a single active form. Back preserves valid values. Changes to target, scope, timing, version or effect invalidate any later acknowledgement. Explain why an earlier step must be reviewed again. Cancel sends nothing. During submission show a clear progress state and what closing the view would do.

**Branching decisions.** If conditional steps are needed, name them early and update the total when the path changes. A quota request may require a justification attachment. A role change may require another approver. A scheduled change needs an effective time and a cancellation window if supported. For long work, offer a full-page wizard with completed steps, private draft recovery and a final comparison.

**Additional example · Create a policy revision**

1. **Select scope.** Choose the effective policy and affected tenants. Show the source version. A global revision needs a conspicuous scope summary.
2. **Edit draft.** Capture the proposed fields, owner and rationale. Preview who would gain or lose capabilities. Saving a draft leaves the current publication intact.
3. **Compare.** Show changed fields and unchanged exceptions. Make a large difference available as a dedicated accessible page.
4. **Request review.** Confirm the version and reviewer, then **Submit for review**. Show the request reference. Subsequent approval and activation have separate outcomes.

## A18. Record walkthrough · Rowan Lee

The visual guide uses page 24 to show the edit alternative and pages 25–28 to follow the suspension decision from the original record. The HTML can also perform these tasks consecutively.

| Point in the workflow | What to show | Evidence of correct behavior |
|---|---|---|
| Members · p. 5 | 12 records, 5 Flagged, 5 Active, 1 Suspended and 1 Invited | Choose Flagged. Five rows match across the sample tenants |
| Inspector · p. 23 | Rowan Lee, MEM-201, North Studio, Design, owner Lena Ford, Flagged | Confirm the target is one membership and the current administrator is Alex Morgan |
| Optional edit · p. 24 | Assigned owner Casey Reed and “Check the assignment with the Design team.” | Saving changes the assignment. The membership is still Flagged. A later action must use the new version |
| Scope · p. 25 | Flagged → Suspended. Reason “Design assignment ended. Membership review complete.” | A blank reason keeps the review on step 1. The affected tenant is North Studio |
| Impact · p. 26 | “Rowan will lose access to North Studio. Other memberships stay unchanged.” | Confirm that eligible ownership remains. Explicitly acknowledge the effect |
| Review · p. 27 | Rowan Lee, ID, scope, change and reason. **Back**, **Cancel**, **Suspend access** | Back preserves the reason. Cancel preserves the original status. The final action runs once |
| Result · p. 28 | Flagged 5 → 4. Suspended 1 → 2. A change reference, actor and timestamp | The row leaves the filtered list. Members still has 12 total records. Tenants shows 11 priority and the global total is 60 |

**Try the alternate ending.** Reset the example. At Review choose **Simulate conflict**. Another administrator changes the assignment. The proposed suspension is not submitted. Choose **Inspect latest**, compare the owner and repeat the review if appropriate.

## A19. Bulk actions, imports and exports

### Batch changes

1. Show exactly what a checkbox selects. Identify ineligible rows and explain why. Keep page selection separate from **Select all eligible matches**. A select-all action must be intentional and reversible.
2. Freeze the reviewed targets and exclusions. For large sets, provide a stable selection summary with a way to inspect members. Never silently include records that arrive after review begins.
3. Group the impact preview by tenant, original state and proposed outcome. Require a new review for a changed eligible population. Do not silently submit a smaller or larger group.
4. Show submitted, accepted, skipped, failed and pending counts with a reconciliation total. Allow the operator to leave a long job and find it again in activity. Explain whether canceling stops pending work or only closes the view.
5. On partial success, retain completed references and show the remaining records with individual reasons. Offer **Review failed records** or **Retry eligible failures** only where safe. Verify unknown outcomes before a retry.

**Jobs example · p. 29.** Seven jobs failed. The operator chooses all seven and excludes two. The final action queues five new attempts. Two jobs remain Failed. There was already one Retry queued record, so the current distribution now contains six in that state. The result should say “5 retries queued.” Do not claim that the work has completed.

**Partial example.** Of five requested retries, three were queued, one became ineligible and one failed. The receipt shows all five outcomes. Retrying only the single eligible failure leaves the three accepted attempts alone.

### File workflows

| Workflow | Steps | Result |
|---|---|---|
| Import | Choose tenant and template → Upload → Map fields → Validate and preview → Review additions, updates and exclusions → Start import | Show accepted, failed and unchanged counts. Provide row-level fixes and a resumable results page. Never infer a privileged role or permission from a missing field |
| Export | Confirm tenant, filters, selection versus all matches, visible fields, format, time zone and count → Review → Create export | Provide ready, processing, expired, canceled or failed status. Explain access changes before opening an old download |
| Scheduled report | Choose authorized scope → Select measures and cadence → Preview recipients, zone and data visibility → Schedule | Show the next run and owner. Editing recipients or scope requires another review. Pause and removal are distinct actions |

The offline example exports all matching fictional records as CSV and excludes notes and reasons. The production experience must honor separate export rights, field restrictions and current scope. A hidden field must never become visible simply by opening a download.

# Part IV · Trust, continuity and delivery

## A20. Who can see, edit and approve

Model the interface around the active actor, current scope, allowed action, target state and dependencies. A role label helps explain available controls. It is never sufficient authorization to perform a change. The product must enforce permissions independently of the interface. Use the actual action and field permissions provided for the current resource.

The matrix illustrates possible responsibilities. Confirm these with the product owner. It is a starting point for design reviews, without granting real access or defining organizational policy.

| Proposed persona | Where they work | Actions to consider | Important limits |
|---|---|---|---|
| Viewer | Assigned overview, modules and records | Inspect permitted details and historical values | Omit edit, state change and bulk mutation. Export requires its own permission |
| Tenant administrator | One or more assigned tenants | Manage eligible members, invite users, edit owned details and request quota changes | Scope is explicit. No cross-tenant reach through search, counts or history |
| Access administrator | Role grants, invitations and sessions | Review effective access, revoke grants and end sessions | Show inheritance, protected ownership and any independent approval requirement |
| Operations administrator | Jobs, integrations and alerts | Review retries, pause connections and acknowledge alerts | A service action grants no billing or role-editing right |
| Billing reviewer | Usage, invoices and subscriptions | Investigate, dispute or request plan review | Keep monetary execution separate from support actions |
| Governance reviewer | Policies, approvals, events and cases | Compare versions, make eligible decisions, open review cases | Respect independent review where required. Historical outcomes have no edit control |
| Cross-tenant administrator | Specifically assigned global tasks | Compare permitted queues and review explicitly allowed cross-tenant operations | Repeat affected environments and tenants in review. A wider view does not imply unlimited actions |

### Design each access state

- **Unavailable destination.** Omit restricted navigation, search hits, names, badges and counts. For a direct link use a safe explanation and a route to available work. Avoid exposing whether an inaccessible object exists.
- **Readable but not editable.** Present charts, data alternatives and allowed record details. A compact read-only message explains the limit. Offer **Request access** only if a real workflow exists.
- **Normally allowed but blocked.** Show the relevant action with an accessible explanation such as “Assign another owner before suspending this membership.” Include a safe next action. Avoid tooltip-only explanations on disabled buttons.
- **Requires approval.** Replace the commitment with **Submit for approval**. Show the reviewer, proposed change and pending state. A submitted request is distinct from an applied change.
- **Permission revoked during work.** Shield restricted fields, remove invalid controls, clear cross-scope selections and explain the changed access. Retain a draft only where the same person may still access it. Refresh counts and results from the permitted scope.

### History, conflicts and receipts

Use **Changes** for a useful human-readable record of work. Include the acting identity, timestamp with zone, tenant, entity and ID, action, approved before/after differences, outcome, reference, reason when visible, and a link to permitted evidence. Group bulk work under its operation reference with individual results. Protect sensitive values even when showing a difference.

| Condition | Message | Appropriate action |
|---|---|---|
| Edit conflict before submission | “This membership changed while you were reviewing it. Nothing was submitted.” | **Inspect latest** and review the new decision. Show the original proposal only if still accessible |
| Unknown outcome after submission | “We could not confirm the result. Check activity before trying again.” | **Check activity** and reconcile the operation reference. Keep duplicate submission unavailable while uncertain |
| Queued work | “5 retries queued. The jobs have not finished yet.” | **View attempts** with the current state of each attempt |
| Partial completion | “3 queued, 1 skipped, 1 failed.” | **Review remaining records** with individual explanations |
| Changed successfully | “Rowan Lee’s access to North Studio was suspended.” | **View history** and **Back to members** |
| Separate review for immutable evidence | “Review case opened. The original outcome remains Denied.” | **Open case** and **View event** |
| Reversible administrative change | “The connection is paused. New syncs are on hold.” | Offer **Review resume** with the expected backlog. Show Undo only if it can truly restore the prior state |


---

> Continues in [`PLAYBOOK_ADMIN_UI_UX_PART3-codex.md`](PLAYBOOK_ADMIN_UI_UX_PART3-codex.md).
