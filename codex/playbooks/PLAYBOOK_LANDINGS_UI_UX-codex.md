---
id: LANDINGS_UI_UX
version: 1.0.0
status: draft
last_reviewed: 2026-12-27
review_cadence_days: 30
owner: design-system + frontend + accessibility
depends_on: [UI_UX]
---

# PLAYBOOK_LANDINGS_UI_UX-codex.md — Landing page design for React web

<!-- Generated from PLAYBOOK_LANDINGS_UI_UX.md by generate-playbooks-codex.py. -->

> **Codex CLI** · [Catalog](../README-codex.md) · [Shared source](../../PLAYBOOK_LANDINGS_UI_UX.md)
>
> Use `codex-ollama` or `codex-openai`. Route `src/**/landing*/**` through `$recon` and record the applicable checks in `$spec-verify`.

**Scope** · Public landing pages in `landings`, from the first impression through the first confirmed outcome. Applies to Home, Features, Pricing, Enterprise, Contact and focused campaigns. Covers visual design, content on the interface, interaction and accessibility.

**How to use it** · Start with the visitor's question (§1). Choose a page sequence (§2) and an art direction (§3). Compose with §§4–7. Walk the actual interaction in §§8–10 and review with §§11–13. For a redesign, start with the first point where the current page loses the visitor.

**Relationship to the existing playbooks** · This document specializes the web UI rules in `PLAYBOOK_UI_UX-codex.md` §§3–4, 5.1, 7.2 and 12–14. The frontend references (FRONTEND §2 and FRONTEND_PART2 §§5–6) supply names for existing React surfaces, brand identity, localized content, media and motion. All design decisions needed here are described below. Engineering architecture, deployment, search strategy, campaign operations and authenticated product screens are outside scope.

**Rule strength** · **Required** protects understanding, truthful choices, operability and accessibility. **Default** gives a starting composition to adjust for the brand, language and content. **Optional** patterns earn their place by answering a specific question. The examples use fictional brands, sample data and illustrative offers.

## 1. Define the decision before drawing the page

Fill in one row per decision. Keep the answers beside the first mockup. A missing claim can be removed or replaced by a demonstration.

| Decision | What to write | Example · Pliego |
|---|---|---|
| Visitor and arrival | Who landed here and what did the previous link promise? | Accounts payable lead following “Compare an invoice with its purchase order” |
| Immediate question | What do they need to recognize first? | Can I see a mismatch before I pay? |
| Visible evidence | What can they inspect on this page? | Two sample amounts and the exact difference |
| First action | Label, destination and resulting state | “Review an example” opens the matching details in the page |
| Commitment | What, if anything, are they agreeing to? | The sample is open. A separate form requests a demo |
| Main hesitation | Which answer belongs next to the action? | “Sample data. No upload required.” |
| Distinctive detail | What visual element comes from the work itself? | A line connecting corresponding amounts on two documents |
| Smallest useful view | What must survive at 320 CSS px? | Both labels, both amounts, the difference and an operable action |

**Required** · Keep one visually dominant next action per decision. Several routes can coexist on a homepage. Use one clear way to begin and give other routes quieter labels. Repeat a CTA when it still makes the same promise. Change the verb when the commitment changes.

**Default** · Sketch two alternatives using the same content. In one, lead with the outcome. In the other, lead with the evidence. Keep the version in which a visitor can explain the offer, point to its evidence and predict the click with less effort. If both work, favor the composition that retains its hierarchy on a narrow screen.

## 2. Choose the shortest useful sequence

Use this table as a menu. Remove any section that repeats a previous answer. A visitor arriving for a price or a form can start there.

| React page reference | Visitor's question | Suggested reading order | First useful action |
|---|---|---|---|
| `HomeLandingPage` | Is this relevant to me? | Specific outcome → recognizable example → paths by task → evidence → next step | Explore the principal use case |
| `FeaturesLandingPage` | How does this handle my task? | Task → input and result → control or constraint → related capability | Try the sample |
| `PricingLandingPage` | What will I pay for my situation? | Billing basis → plans and totals → material differences → limits and terms | Select a plan with its cycle |
| `EnterpriseLandingPage` | Will this fit our constraints? | Use case → relevant evidence → rollout and responsibilities → verified controls → contact | Request a discussion |
| `ContactLandingPage` | What happens when I get in touch? | Purpose and expectations → essential fields → confirmation or recovery | Send the request |
| Focused campaign | Is this exactly what I clicked for? | Matched promise → evidence → action → remaining objection, if any | Fulfill the original offer |

### 2.1 Section rhythm

1. **Orient.** Establish one focal point with the headline, result or object.
2. **Explain.** Move closer to a detail. Show the relevant crop, line item, excerpt or interaction.
3. **Resolve doubt.** Put the strongest supporting evidence next to the claim it supports.
4. **Offer a next step.** State the consequence and make it easy to act or leave.

Vary scale with purpose. A full-width opening can give way to a tight annotated detail, a quiet paragraph and a short closing action. Keep a shared alignment edge through those changes. Use equal cards for genuinely comparable choices. Use an ordered sequence for steps and a figure with a caption for evidence.

**Editing test** · Read only the H1, section headings and action labels. They should tell a coherent story. Replace headings such as “Our features” with the point the visitor would otherwise have to find in the paragraph.

## 3. Choose an art direction from the evidence

| Direction | Choose it when… | Composition and visual signature | Narrow-screen adaptation |
|---|---|---|---|
| **A · Product close-up** | The value is visible in one specific result | Offset split. Put a short promise on one side and the real task detail on the other. Repeat one annotation from the product | Recompose the crucial rows as a labeled figure. Keep the result in readable type |
| **B · Editorial sample** | The value is expertise, judgment or a deliverable | Large type, generous margins, a clear baseline and a marked-up excerpt. Use a single accent like an editor's mark | Keep the headline and the most revealing excerpt. Link to the complete sample |
| **C · Interactive comparison** | A change is easier to perceive by trying it | One large working surface with explicit before/after states. Keep the control next to the output | Retain a tap and keyboard alternative, a descriptive result and one visible control group |

### 3.1 Three examples of visual direction

- **A · Pliego, invoice matching.** Off-white ground, dark teal text and a fine matching line. The eye travels from “Catch differences before you pay” to two amounts and their difference. The same alignment line returns in the expanded example. A full finance dashboard would bury the comparison.
- **B · Margen, a planning workshop.** Warm paper, an editorial serif for the headline and a red pencil mark on a sample action plan. “Leave the workshop with an owner for every priority.” Let one completed row reveal the quality of the deliverable. “View a sample plan” opens a readable sample.
- **C · Pulso, an audio editor.** A dark canvas gives a bright waveform room to show a pause. “Trim the pauses in your recording.” Visitors choose the original or edited clip, then press play. Include the duration change, a transcript and a written description of the edit.

**When the offer is visual or physical** · Let a photograph show scale, material or use. Choose a crop with a clear subject and a quiet region for text, or move the text outside the image. Preserve the relevant detail in the mobile crop. For a service without client assets, a sample deliverable can do more work than a stock portrait.

**Default** · Pick one recognizable detail and reuse it once with a second purpose. Use depth to show overlap, a gradient to separate planes, or a border to define a control. Remove any effect that competes with the result. If every section looks like a separate template, unify the type scale, edges and treatment of evidence.

### 3.2 Optional treatments for a distinctive page

| Treatment | When it helps | How to keep it usable |
|---|---|---|
| Asymmetric grid (bento) | One main task has two related, smaller results | Give the main result the most space. Keep the same reading order when stacked. Avoid a grid of interchangeable icon cards |
| Edge-to-edge photography | Material, craft or setting is part of the decision | Define a focal point and a different mobile crop. Put copy on a solid surface if contrast varies |
| Layered product detail | Two objects have a real relationship, such as a document and its annotation | Keep both labels visible. Remove overlaps before shrinking the type |
| Sticky visual with short chapters | A single object changes over two or three steps | Preserve normal scrolling. Switch to inline figures on short screens or with reduced motion |
| Before/after reveal | The difference itself is the evidence | Start with a useful comparison. Offer discrete labeled controls alongside any slider |
| Oversized type | A short, distinctive phrase carries the idea | Stress one meaningful phrase. Check the longest locale, avoid clipped letters and let the text wrap |

**Selection rule** · Try one treatment in the opening and keep the next section quieter. If a visual device obscures the evidence at any width, simplify the device first.

## 4. Compose the opening view

### 4.1 Header and navigation

- Use the configured brand mark or lockup, a small number of meaningful destinations and the relevant next step. Respect the mark's clear space, minimum size and light/dark variants.
- On a focused page, keep only navigation needed to evaluate the offer, change language or theme where offered, and leave. Put supporting links in the footer.
- Collapse links when labels stop fitting. The menu control has a visible or accessible name, expanded state and keyboard operation. Closing a menu returns focus to its trigger. Following an anchor reveals the destination heading.
- A sticky element earns its space on long pages. Never stack a permanent header, bottom action and consent panel over the reading area. Remove redundant sticky actions on short screens or while the keyboard is open.

### 4.2 Hero

| Element | Default | Reject in review |
|---|---|---|
| Context line | Add the audience, product category or offer only if the headline needs it | A decorative label that repeats the headline |
| H1 | One concrete outcome in the visitor's language. Aim for 1–3 natural lines on a wide screen | Rotating words, forced line breaks across locales or an unqualified superlative |
| Supporting copy | Explain how it works or where it applies in one or two sentences | A second slogan |
| Primary CTA | Verb + specific object or outcome. Show the commitment nearby | A button promising access that leads to a sales form |
| Secondary path | A quieter text link for a distinct question, when useful | Two visually equal buttons pointing to the same place |
| Focal visual | Show one result at readable scale. Label sample data and simulated interactions | An unreadable screenshot in a decorative device frame |

At ordinary mobile sizes, bring the offer and a meaningful first action close to the start. Let content determine height. A fixed full-screen section can push the evidence down or clip longer copy. At high zoom, prioritize intact reading order and access to every control.

## 5. Use the design system to build hierarchy

**Required** · Use the active project's tokens for color, typography, spacing, radius, borders, elevation, focus and motion. Brand configuration supplies the isotype and color pairs. Reuse the web system's primitives and states. The values below are **design starting points** for mapping to tokens. They are neither component literals nor universal limits.

| Role | Narrow layout | Wide layout | Adjustment rule |
|---|---|---|---|
| Content frame | 4 columns, 16–24 px outer space | 12 columns, 1120–1280 px maximum content width | Cap prose separately from the canvas |
| Split hero | 1 column | Start at 5/7 or 6/6, including the inter-column gap in the grid | Stack when either the copy or the proof stops fitting |
| Section spacing | 48–72 px | 80–128 px | Use the smaller interval for related content |
| Group spacing | 8–12 px within a group, 20–32 px between groups | 8–16 px within, 24–40 px between | Keep a label closer to its own value than to the next value |
| Display heading | 36–48 px | 56–80 px | Start around 1.05–1.15 line height. Check accents and descenders |
| Section heading | 28–36 px | 36–52 px | Keep a clear step below the display heading |
| Body / lead | 16–18 / 18–20 px | 16–18 / 18–22 px | Use 1.45–1.65 body line height and about 45–70 characters per line where space allows |
| Primary control | Aim for 44–48 CSS px minimum height | Same comfortable target | Let translated labels wrap and control height grow |

### 5.1 Color, type and surfaces

- Pair `brand.primary` with `brand.primaryForeground`. Use `surfaces` for planes and `text` roles for reading. Reserve `semantic` roles for actual meaning. An accent can highlight a finding without implying success or failure.
- If the brand hue fails on a background, select an approved accessible pair or place the hue on a nonessential detail. Check hover, focus, error and every supported theme over the actual media crop.
- Start with one highly legible family. A second display face can signal an editorial voice. Use tabular numerals where amounts align, and a consistent icon family. Label unfamiliar symbols.
- Choose a common radius and edge treatment. Prefer whitespace or a rule between related groups. Reserve a raised surface for an object that actually sits above another plane.
- Inspect the design in grayscale and at thumbnail size. Find the headline, result and action. If every block carries the same weight, remove competing fills and oversized labels before enlarging the CTA.

## 6. Make the claim inspectable

| Evidence available | Show | Keep honest |
|---|---|---|
| Working product | One task with an initial state, action and visible result | Make live controls work. Treat screenshots as figures |
| Sample or prototype | A marked example with realistic, non-sensitive content | Identify the sample before interaction. Describe any limits |
| Customer story | A specific situation, intervention and outcome with attribution | Use approved quotes, names and logos. Preserve context |
| Measured outcome | A figure with unit, comparison, period and relevant population | State the basis and link to the supporting detail when available |
| No approved results yet | Process, specimen, annotated output or scope of delivery | Omit unsupported metrics, endorsements and trust badges |

**Default** · Put proof at the point of doubt. Place a billing example alongside pricing and an excerpt alongside a service promise. A testimonial carousel should never be the only way to find evidence. Use a static quote or a short list first.

**If a chart helps the decision** · Give the chart a takeaway title, labeled units, accessible summary and equivalent values. Use direct labels or shapes alongside color. Make details available by keyboard and tap. Distinguish measured values from projections. Two numbers often fit better in aligned text.

## 7. Design the decision points

### 7.1 Actions and microcopy

**Required** · A link takes the visitor to a destination. A button performs an action, reveals a panel or submits a form. Use the visible label as the basis of the accessible name. A CTA must accurately predict the next screen or state.

| If the visitor will… | English | Spanish · Argentina | What should happen |
|---|---|---|---|
| Inspect sample data | Review an example | Revisar un ejemplo | Reveal the promised example without introducing a new gate |
| View a sample document | View a sample plan | Ver un plan de muestra | Open a readable plan with a clear return path |
| Send a lead request | Request a demo | Solicitar una demo | Show a request form or submit the clearly labeled request |
| Pick a time | Choose a time | Elegir un horario | Show available slots and time zone |
| Confirm a selected slot | Confirm booking | Confirmar reserva | Confirm the exact time only after acceptance |
| Continue with a plan | Choose Team | Elegir Equipo | Carry the selected plan and billing cycle into the next screen |

For a download, include the format and size when known. For an external booking tool, identify the destination before leaving. For a trial, disclose payment requirements, duration and what follows. Show only terms the offer actually supports.

### 7.2 Pricing and comparison

1. Name the billing unit, currency, cycle, quantity and any material exclusions. Keep the actual amount due near the action.
2. Make monthly and annual options explicit, including the selected state. Update every affected price, total, qualifier and accessible description together. Keep focus on the control.
3. Compare the same attributes in the same order. Emphasize a plan with a concrete reason such as team size. Avoid unsupported popularity labels.
4. Stack plans on small screens. Repeat the labels that a desktop row header would provide. Keep the billing basis in each decision area. For many features, offer a focused comparison of selected plans.
5. If pricing requires a quote, say what determines it and how to request it. Do not render an unknown price as zero.

**Illustrative calculation** · Team covers five seats. Monthly billing is USD 30 per month. Annual billing is USD 288 charged once a year, equivalent to USD 24 per month. The difference over twelve months is USD 72. In the annual view, the USD 288 commitment must be visible before “Choose Team”.

### 7.3 Questions, final action and footer

Resolve material constraints next to the affected choice. Reserve an FAQ for residual questions. Use a plain list for short answers or individually operable disclosures with expanded states for longer ones. Keep all core information accessible without a hover.

At the end of a long page, restate the specific outcome and the next action. Include a consequence or prerequisite if useful. Give the footer the correct project identity, contact path and relevant information links. Skip a redundant closing banner when the page ends in the working form.

## 8. Carry the interaction through to completion

### 8.1 Forms and scheduling

- Ask only for fields needed to complete this step. Use visible labels, text indicators for required or optional fields, appropriate input types, autofill and a single-column reading order. Allow paste.
- Place any use-of-data explanation by the relevant field or submit action. Give optional marketing consent a separate, unchecked choice. Give equivalent consent choices comparable visibility.
- Validate on blur or submit, then recheck an invalid field as it changes. Describe the correction next to the field and associate it programmatically. On failed submission, focus a summary with links to the invalid fields. Preserve entries during correction.
- For scheduling, show duration, time zone, selected date and time, and the final action. If a slot disappears, preserve contact details, explain the change and offer available alternatives.
- Use inline forms for a primary contact task. A dialog may help with a short, reversible preview. Name it, move focus in, contain focus while open, support Escape and a visible close action, then restore focus to the trigger.

| State | What the visitor sees | Interaction and recovery |
|---|---|---|
| Ready | Purpose, necessary inputs, expected next step | Natural tab order and visible action |
| Invalid | “Enter an email in the format name@example.com.” | Linked error, correction and retained values |
| Sending | “Sending request…” in a stable action area | Announce status. Prevent duplicate submission |
| Confirmed request | “Request received. We'll contact you by email to arrange a time.” | Persistent confirmation and an appropriate next step |
| Confirmed booking | Date, time, time zone and useful follow-up options | Offer calendar or change actions if supported |
| Known failure | “Your request wasn't sent. Your details are still here.” | Preserve inputs and offer retry |
| Unknown outcome | “We couldn't confirm whether the request arrived.” | Offer a status check or contact path before another attempt |
| Offline or unavailable | Explain the unavailable part of the page | Keep readable content and a usable alternative |

A request and a booking are different commitments. Never display a scheduled meeting after collecting only a contact address. Use a persistent region for important results. Announce changes without stealing focus on every keystroke.

### 8.2 Interactive showcase

**Default** · Start with a meaningful example already visible. Give the visitor one action that visibly changes the output. Label the selected state and the change. Provide a way back to the original. If the interaction fails, retain a readable example and an alternate next step.

**Example · Pulso** · Show “Original · 18 s” and “Edited · 12 s”. Selecting a version changes the waveform, available playback and duration. Playback starts only on request. Provide play, pause, a transcript and a text description such as “Two pauses totaling six seconds were removed.” Do not require hearing the audio or dragging a handle to understand the change.

## 9. Make the page work at every size

| Condition | Design response | Check |
|---|---|---|
| Narrow container | Stack the promise, action and proof in a coherent order. Recompose a complex figure around the result | At 320 CSS px, text and controls reflow without page-level horizontal scroll |
| Intermediate width | Switch layouts as soon as the copy or subject becomes cramped | Drag through the breakpoints. Check the widest translated label |
| Large screen | Cap line length and visual width. Expand breathing room where it helps grouping | The action stays attached to the offer |
| Zoom and larger type | Allow height growth, wrapping and text-spacing changes | Test 200% text resize and 320 CSS px reflow separately |
| Touch and keyboard | Give touch interactions visible controls, generous targets and a keyboard path | No hover dependency, drag-only step or obscured focus |
| Another locale | Localize headings, actions, errors, media alternatives, amounts and dates | Check 30–40% text expansion and supported right-to-left layouts |
| High contrast or missing imagery | Keep boundaries, names, state and supporting text meaningful | Verify forced colors, disabled imagery and brand variants |

Write complete messages in each page's language resources, including captions, accessible names and confirmation text. Preserve the task, chosen plan and harmless in-progress input across a language change where possible. Use locale-aware formats and identify ambiguous currencies and time zones. Do not bake necessary copy into artwork.

### 9.1 Accessibility baseline

**Required** · Apply the parent playbook's WCAG 2.2 AA target. These checks capture frequent landing-page issues and are a subset of the full review.

- Use a descriptive page title, correct document language, skip link, landmarks, one clear H1 and a logical heading hierarchy. Match reading order and keyboard order.
- Maintain at least 4.5:1 contrast for normal text, 3:1 for large text and 3:1 for essential non-text controls and graphics. Use a visible focus treatment with at least 3:1 contrast against adjacent surfaces as a project rule.
- Use 24 × 24 CSS px as the project floor for standalone controls. Aim for at least 44 × 44 for touch. Leave clear separation between adjacent actions.
- Use meaningful alternative text for informative images and empty alternatives for decoration. Avoid repeating a brand name twice in a linked mark and wordmark. Provide captions, transcripts and audio description as appropriate.
- Use native controls and keyboard behavior. Space or Enter activates a button. Enter follows a link. A disclosure exposes its expanded state. No sticky element may cover the active field or focus indicator.
- Test with a keyboard and a screen reader through the first confirmed outcome, including at least one correction. Automated checks alone cannot establish that a visitor can complete the task.

## 10. Use motion and media to explain change

| Pattern | Starting point for existing motion tokens | Reduced motion or static equivalent |
|---|---|---|
| Press, hover or focus | Immediate focus, 100–160 ms for nonessential visual feedback | Immediate contrast, border or state change |
| Change of sample or price | 160–240 ms, anchored to a stable area | Replace in place. Announce the new value |
| Short disclosure or preview | 180–280 ms, subtle opacity or displacement | Open and close immediately, preserving focus behavior |
| Hero illustration | Optional single reveal of a secondary detail | Show the completed visual from the start |

**Required** · The headline, main action and key evidence are available without waiting for animation. Respect reduced motion, preserve normal scrolling and give users control over time-based content. Avoid flashing, automatic audio, forced intros, looping decorative movement and scroll-locked storytelling.

**Media** · Reserve the final aspect ratio before loading. Prioritize the opening visual when it carries the message. Defer distant media. Use a still poster and an explicit play action for video. If a visual fails, retain an explanation and a stable action area. Do not let a late font, embed or banner move a control out from under the pointer.

**Experience targets inherited from UI_UX** · Where field data exists, check the 75th percentile for LCP ≤ 2.5 s, INP ≤ 200 ms and CLS ≤ 0.1. Before release, inspect a slow load, trigger the primary action early and check for visible movement. A design review alone cannot certify field performance.

## 11. Map the design to the React surfaces

The names below mirror the frontend playbooks. They identify where design decisions are visible. Use only the sections needed for the selected story.

| Existing surface | UI/UX responsibility | Review with |
|---|---|---|
| `LandingLayout` and `BrandIsotype` | Brand, navigation, locale, theme, skip link and footer | Compact menu, long labels, brand variants and focus return |
| `HeroSection` | Promise, supporting copy, action and focal evidence | Wide and narrow composition, long title, unavailable image |
| `InteractiveShowcaseSection` | Initial example, action, changed result and reset | Keyboard, touch, reduced motion and static fallback |
| `MetricsPreviewD3Section` | Optional visual evidence for a decision | Labels, units, summary, equivalent values and responsive redraw |
| `PricingComparisonSection` | Plans, billing cycle, material differences and selection | Both cycles, narrow layout and continuity into the next step |
| `CtaBannerSection` | A renewed invitation after a meaningful answer | Label, destination, contrast and actual consequence |
| `ContactLandingPage` | Minimum information, validation, confirmation and recovery | Invalid, pending, confirmed, failed and unknown outcomes |

Use project identity and semantic tokens for all variants. Keep localized content in the existing `{page}_{lang}.json` convention. Preserve the behavior of the existing image, dialog and Motion primitives. A public page can be complete without a chart, animation, pricing grid or dialog.

## 12. Worked example · Pliego from arrival to confirmation

**Starting point** · “Unlock the future of finance” with “Get started”, a full dashboard screenshot and a row of generic benefit cards. The visitor still has to infer the task, the result and the cost of clicking.

| Moment | Revised interface | Why it belongs here |
|---|---|---|
| Arrival | “Catch differences before you pay.” Supporting text names invoices and purchase orders | Matches the task that brought the visitor here |
| Evidence | Sample order OC-42 · USD 1,250. Invoice F-108 · USD 1,290. Difference · USD 40 | A single discrepancy can be checked by inspection |
| First action | “Review an example” reveals matching rows and the line responsible for the difference | Lets the visitor verify the product before submitting a form |
| Detail | Materials match at USD 1,200. Freight is USD 50 on the order and USD 90 on the invoice | Explains the entire USD 40 difference |
| Next decision | “Request a demo” leads to a short form. “We'll email you to arrange a time.” | Makes the new commitment explicit |
| Outcome | Confirm a received request, or retain the email and offer a recovery path | Gives the visitor a clear ending |

**Mobile change** · Keep the two totals and difference together. On expansion, use one group per item with explicit “Order” and “Invoice” labels. Let the visitor collapse the example without losing their place. Keep the contact step below the example.

**If the source link promised a demo** · Lead with “Request a demo” and show the example as the quieter alternative. The evidence stays the same. The visitor's intent changes the hierarchy.

## 13. Review and handoff

### 13.1 Visual critique

| Symptom | First change to try | Retest |
|---|---|---|
| The page could belong to any brand | Replace the generic motif with a detail from the product or deliverable | Cover the logo. Can someone still recognize the task? |
| The hero feels crowded | Remove a competing badge, action or floating panel | Check the reading order at thumbnail size |
| Every section feels identical | Replace one card grid with a close-up and a caption | Scan the page using headings and figures alone |
| The screenshot is unreadable on a phone | Rebuild the essential detail as labeled text or choose a tighter crop | Ask the visitor to identify the actual result |
| The page looks polished but the next step is unclear | Name the action and show its consequence | Ask what will happen before the click |
| The form feels risky | Remove unnecessary fields and explain the follow-up | Check that the confirmation matches the promise |

### 13.2 Acceptance checklist

Use **pass**, **needs work** or **not applicable** for each relevant check. Record the affected width, language, state and observed issue. A visual preference is a design decision. A broken path, misleading claim or inaccessible action blocks acceptance.

- [ ] A first-time visitor can identify the offer, the evidence and what the main action does.
- [ ] The first view contains a recognizable brand or product detail, a clear hierarchy and legible proof.
- [ ] Claims, assets, data, terms and CTA destinations have been checked. Examples are identified.
- [ ] Every retained section answers a distinct question. No essential term is hidden in an FAQ.
- [ ] The layout works at 320, 390, 768, 1024 and 1440 CSS px and between these reference widths. Check a short landscape viewport too.
- [ ] Supported themes, long translations, text resize, contrast, focus, reduced motion and missing media have been reviewed.
- [ ] The main journey works by touch, keyboard and screen reader. Escape, Back and recovery preserve context.
- [ ] The chosen plan, cycle or sample remains consistent. Requests, bookings and unknown outcomes are distinguished.
- [ ] Slow loading leaves the message readable and the action stable. Field targets are reported only when measured.

### 13.3 Reusable brief for a designer or coding assistant

> Design or review the public React landing page for **[audience]** arriving from **[promise]**. The visitor should be able to **[decision]** using **[available evidence]**. The primary action **[label]** leads to **[destination and resulting state]**. Resolve **[main hesitation]** beside the relevant choice.
>
> Compare two compositions using the same content. Choose one and explain the visual detail that belongs to this brand. Show the opening, the key evidence and the post-click state at narrow and wide widths. Specify the behavior with longer copy, keyboard, reduced motion, unavailable media and a failed action. Reuse the existing brand and web components. Mark missing evidence. Never invent testimonials, customer logos, prices or results.
>
> Return the section order, final interface copy, visual hierarchy, responsive changes, interaction states and any unresolved review checks. Distinguish observed results from checks still to run.
