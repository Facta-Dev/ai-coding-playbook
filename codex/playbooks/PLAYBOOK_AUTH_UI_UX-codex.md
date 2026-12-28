---
id: AUTH_UI_UX
version: 1.0.0
status: draft
last_reviewed: 2026-12-27
review_cadence_days: 30
owner: design-system + frontend + accessibility
depends_on: [UI_UX]
---

# PLAYBOOK_AUTH_UI_UX-codex.md — Authentication design for React web

<!-- Generated from PLAYBOOK_AUTH_UI_UX.md by generate-playbooks-codex.py. -->

> **Codex CLI** · [Catalog](../README-codex.md) · [Shared source](../../PLAYBOOK_AUTH_UI_UX.md)
>
> Use `codex-ollama` or `codex-openai`. Route `src/**/auth/**` through `$recon` and record the applicable checks in `$spec-verify`.

## Parts

This playbook is split so each file stays navigable. Sections keep
their original numbers; a reference to a section not in this file lives in a
sibling part.

| Part | File | Covers |
|---|---|---|
| 1 | [`PLAYBOOK_AUTH_UI_UX-codex.md`](PLAYBOOK_AUTH_UI_UX-codex.md) | 1. Choose a presentation, then keep every task reachable … 10. MFA and alternate access |
| 2 | [`PLAYBOOK_AUTH_UI_UX_PART2-codex.md`](PLAYBOOK_AUTH_UI_UX_PART2-codex.md) | 11. Session interruption, logout and device management … 16. Design references |


**Scope** · Public account access, recovery, verification, device pairing, session interruptions and exit. This is a UI/UX specification for the React web `auth` module. It describes what people see, understand and control. Identity protocols, storage, backend implementation and deployment belong to their respective engineering specifications.

**Start here** · Choose a presentation in §1. Map the entry and return in §2. Compose the interface with §§3–4. Follow the relevant journey in §§5–11. Use §§12–16 to review states, accessibility, integration and acceptance. The companion visual guide shows the same tasks in three different brands.

**Authority** · `PLAYBOOK_UI_UX-codex.md` supplies the web design system, form behavior and accessibility baseline. The two frontend references supply the component names, localized content convention and dialog behavior. Proposed screens are marked in §14. All product names, accounts, URLs, codes and times in the examples are fictional.

**Required** means the interaction must preserve understanding, privacy, user choice or access. **Default** means the recommended starting composition. **Conditional** means the capability must be supported by the product before its control or promise appears.

| Task | Playbook sections | Visual guide pages |
|---|---|---|
| Compare desktop and mobile sign-in layouts | §§1–5 | 1–3 |
| Create an account or reset a password | §§5 and 7 | 4–6 |
| Return from Google, verify an email or complete MFA | §§6, 8 and 10 | 7–10 |
| Enter the pairing URL and code, review the device and resolve errors | §9 | 11–17 |
| Resume a session, sign out or disconnect a device | §11 | 18 |

## 1. Choose a presentation, then keep every task reachable

| Variant | When to use it | Wide layout | Narrow layout | Distinctive treatment |
|---|---|---|---|---|
| **A · Centered page** | Direct links, high-intent entry, recovery and device activation | A compact form centered in a quiet canvas, brand above the task | One column without an outer card when space is tight | Pliego uses mint, deep green and aligned labels |
| **B · Split page** | A dedicated branded entry where product context helps recognition | Place the form on a stable surface beside one product detail | Remove the decorative panel first. Keep the brand and current task | Pulso uses a dark form surface and a single waveform |
| **C · Contextual modal** | A visitor needs access to continue a task on a public page | One named dialog over the paused page. Replace its contents between steps | Use a full-screen dialog when height, keyboard or zoom requires it | Margen uses a paper surface, editorial heading and restrained red action |

The example brands illustrate art direction. Each project can use all three layouts with its own identity.

### 1.1 Required coverage in every variant

| Task | A · Centered page | B · Split page | C · Contextual modal |
|---|---|---|---|
| Login | Email and password, Google, recovery, registration and pairing links | Same actions in the form column | Same actions within one dialog and a visible Close control |
| Register | Create account → verify email if required | Replace the form while the brand panel stays quiet | Replace dialog content. Back returns to sign-in |
| Forgot password | Request → neutral inbox guidance → reset → sign in | Same sequence, including an unavailable link | Request and guidance in place. A link opened elsewhere has a full-page equivalent |
| Google authentication | Provider handoff → return → required checks | Same controls, approved dark or light provider treatment | Pause dialog interaction during the provider handoff. Restore one dialog or its standalone equivalent |
| Account validation | Email link or verification code → verified state | Keep the challenge in the form column | Replace the step. A direct link works without the original modal |
| Pairing | Open the URL → enter code → establish identity → review → approve or decline → status | Preserve matching details and account choice beside the action | Enter and review in the same dialog. Direct visits can use an independent page |
| MFA and recovery | Challenge → alternate factor or recovery → resume | Same journey without dependence on the illustration | Replace the active step, preserving the reason for sign-in |
| Expired session and sign-out | Reauthenticate or leave → specific outcome | Same | Return to a safe background or independent access page |

**Required** · A modal has a standalone entry for external links, reloads and provider redirects. A person opening an email, a bookmark or a pairing URL must never need the page that first launched a dialog. Use the same labels, required checks and outcomes across presentations.

### 1.2 When to change the presentation

- Prefer A for an unknown entry point, a time-sensitive recovery task or a short viewport. A split page can collapse to A as the form needs more space.
- Use B when the brand panel helps people recognize the service. Keep the task name, verification instructions and all controls in the form column.
- Use C when returning to the invoking task is valuable. Promote it to a full-height dialog or a standalone page if the current step would create nested scrolling, obscure a field or depend on an unavailable background.
- Preserve harmless progress when a layout changes. Resizing alone must never resubmit, dismiss a challenge or start an approval.

## 2. Define the entry, the current check and the return

Before designing an auth flow, write down the answer to each question.

| Question | Example answer |
|---|---|
| What brought the person here? | They selected “Save this plan”, opened a verification link or typed the URL shown on another device |
| What is the immediate task? | Sign in, create an account, recover access, verify an email or enter a pairing code |
| Which identity matters? | The account and, where relevant, the organization that will receive or grant access |
| What will the next action actually do? | Check a code, start a provider flow, request a message, approve access or return to the task |
| What happens on Back, Close or Cancel? | Return one step, dismiss the surface, abandon a local attempt or explicitly decline a device |
| What proves completion? | A confirmed session, verified email, changed password, accepted approval or confirmed device connection |
| Where should the person land? | The intended in-product task, the pairing review, a specific success screen or a safe home |

### 2.1 Name each check precisely

| What the product checks | User-facing title | Input or source | Successful outcome |
|---|---|---|---|
| Account credentials | Sign in | Email and password or a supported provider | Continue to any further required step, then establish the session |
| Account email | Verify your email | Code from the product email or its verification link | Email verified |
| Password recovery link | Choose a new password | A valid recovery link or approved recovery code | Password changed after submission |
| Additional sign-in factor | Verify it’s you | Authenticator, supported delivery method or recovery code | Challenge completed |
| Pairing request | Enter your device code | Short code shown by the other device | Request located and ready for identity checks or review |
| Device authorization | Pair this device? | Verified account, matching request and explicit decision | Approved or declined |
| Connection on the initiating device | Device connected | Confirmed connection status | Device can be used |

**Required** · Never ask someone to paste a raw authentication token, provider credential, reset link or session identifier into a generic “Token” field. Say where to find the human-readable code. A correct pairing code identifies a request. The account check establishes who is acting. Approval determines what the device may access.

### 2.2 Return rules

- Preserve the intended in-product task through sign-in, registration, verification, Google and MFA when a valid continuation exists. After each checkpoint, re-evaluate the next required step.
- A person who started pairing returns to a review of the device and current account. Signing in, changing accounts or completing MFA must never approve the request.
- Resume the original location after ordinary login. Ask again before a payment, publication, deletion, account link or device authorization. Do not replay a consequential action on return.
- If the destination is unavailable, explain the change and offer a safe route. If the original tab is gone, make the return screen useful on its own. Handle a second tab that already completed the task.
- If the original user changes during reauthentication, keep the previous person’s private content and drafts out of the new account.

## 3. Compose the interface

### 3.1 Visual hierarchy

1. **Identify the product.** Show the configured mark and a recognizable product name. Name the workspace only when known and appropriate to reveal.
2. **Name the task.** Use one clear heading. Add a single sentence when the channel, consequence or context needs explanation.
3. **Offer relevant methods.** On account entry, keep Google and email in separate groups, with a quiet “or” divider. Keep Google out of the password submission path.
4. **Group fields and remedies.** Place a visible label above each field, “Show” inside the password control area and “Forgot password?” near the password label.
5. **Name the next action.** Use “Sign in”, “Create account”, “Send reset link”, “Check code” or “Pair device”. Keep one dominant product action per step.
6. **Offer a way out.** Show the relevant switch, alternate method, Back, Close or Decline. Keep help, privacy and terms reachable without competing with the task.

### 3.2 Design references

Map these starting values to the project’s existing tokens. Adapt them to content, script and viewport. They describe the design at normal browser scale.

| Element | Default | Adjustment |
|---|---|---|
| Centered form | 360–420 CSS px usable width | Let it shrink to the available width. Use 16–24 px outer gutters on narrow screens |
| Split composition | Start near 45% visual and 55% form region | Remove the visual when the form, navigation or translated labels become cramped |
| Modal | 420–480 px outer width with 24–32 px padding | Keep clear space around the dialog when possible. Use a full-height surface on small screens |
| Heading | 28–36 px wide, 24–32 px narrow | Let longer titles wrap. Keep the current task more prominent than brand copy |
| Body and inputs | 16–18 px, body line height around 1.45–1.6 | Keep helpers readable and avoid fixed text heights |
| Group spacing | 6–8 px label to field, 16–24 px between fields, 24–32 px between groups | Keep errors and recovery links associated with their fields |
| Controls | Aim for 44–48 CSS px height with comfortable separation | Include reveal, close, back, copy and provider actions in the touch review |
| Code | One labeled field with clear grouping, visible caret and distinct characters | Size to the expected format. Preserve leading zeros and allow complete paste |
| Feedback | Stable inline space by the affected field or action | Expand for multiple lines. Avoid overlaying the keyboard or covering the submit control |

### 3.3 Brand and motion

Use the active brand’s light, dark and monochrome assets. Apply semantic surface, text, primary, focus, success, warning and danger roles. Use icons and text to distinguish an error from an ordinary brand-colored button. A decorative panel should remain understandable when removed entirely.

Keep the initial form visible immediately. Use a subtle change of opacity or position for a step change, generally 120–200 ms with existing motion tokens. Set focus as the next step becomes available. Under reduced motion, switch immediately. Avoid shaking errors, looping backgrounds, timed dismissals and countdowns that announce every second.

## 4. Page and modal interaction contract

| Event | Standalone page | Modal or full-screen dialog |
|---|---|---|
| Enter | Set the document title and focus the main heading on navigation | Label the dialog from its title, make the background inert and put focus inside |
| First focus | A short familiar form may start at its first field if context remains clear | Prefer the heading for instructions, mobile entry and authorization review. Never focus “Pair device” by default |
| Switch tasks | Update title and heading. Preserve only appropriate context | Replace the current step within one dialog. Update its name and focus the new heading |
| Tab and Shift+Tab | Follow the visual and reading order | Cycle within the active dialog while it is open |
| Back | Return to a useful preceding step without reviving a spent link | In-dialog Back moves one step. Browser Back unwinds a recorded step or closes the modal once |
| Close or Escape | Offer a visible exit where useful | Dismiss the active dialog and return focus to the trigger or a logical alternative |
| Outside click | No special behavior | Allow ordinary dismissal for a short reversible step. Prevent accidental loss on critical review. Always provide an explicit exit |
| Provider opens | Keep the original task available for return | Let the provider window receive focus. Restore a single active surface on return |
| Successful completion | Show the verified outcome or take the person to the intended task | Restore the task and focus its next useful control. Keep a persistent outcome when another device is involved |
| Direct visit or reload | Reconstruct the valid step or offer recovery | Use a standalone equivalent when there is no safe invoking page |

**Close is local.** Closing a dialog does not prove that a request was canceled. A “Decline” control communicates an explicit decision. A “Cancel pairing” action should report cancellation only after it is confirmed. If an approval was already sent, let the person check its status.

**Keyboard and scroll.** Lock background interaction only while the modal is active. Use one scroll region, keep Close reachable, bring the focused field and error into view, and restore background scroll on dismissal. Avoid opening a second dialog for registration, forgotten password, MFA or consent.

## 5. Login and registration

### 5.1 Login

| Position | Example interface | Behavior |
|---|---|---|
| Heading | Sign in | Add “Sign in to review this device” when pairing is pending |
| Provider | Continue with Google | Use the approved provider button. Avoid requiring local fields first |
| Email | Email address | Use the account identifier and support saved credentials |
| Password | Password · Show · Forgot password? | Keep the password masked initially. Reveal on an explicit action |
| Product action | Sign in | Enter submits the active form once. Announce “Signing in…” while pending |
| Alternatives | Create account · Pair a device | Both must remain reachable on desktop and mobile |

- Validate an empty field or malformed address specifically. For a rejected sign-in, use “We couldn’t sign you in. Check your details or try another sign-in method.” Keep recovery and alternate sign-in visible.
- Allow password managers, paste and keyboard submission. A password visibility control is a button, preserves the caret, changes its accessible name to “Hide password” and never submits the form.
- Keep the email on a recoverable error. Preserve corrections within the active step where appropriate. Clear secrets on identity change, terminal completion or dismissal. Never carry a password into registration or recovery.
- On a valid first factor, show the next required step. If access is already active, continue to the intended task or show the current account and “Use another account” when identity matters.

### 5.2 Register

1. Present “Create account”, “Continue with Google”, email, a new password and the minimum extra fields the product genuinely needs. Let existing users choose “Sign in”.
2. State the actual password requirements before entry. Show which requirements remain with text, support generated passwords and allow full paste. Never invent a rule or add a second password entry without a reason.
3. Put the required terms and privacy information near submission. Explain the effect of Google registration before the provider action where necessary. Keep optional marketing separate and unchecked.
4. Label the action “Create account”. If the next action only sends a verification code before creation, use “Send verification code” and describe what follows.
5. After submission, show the confirmed outcome or a neutral next step appropriate to the account policy. Avoid revealing whether a private address is registered through a unique message, badge, provider hint or recovery path.
6. If verification is required, open §6. On success, resume the original task. If a pending device request is still valid, show its review before asking for approval.

### 5.3 Field behavior

| Field | Interaction | Example correction |
|---|---|---|
| Sign-in email | Visible label, email keyboard, account autofill with `username` where email is the identifier | “Enter an email address, such as name@example.com.” |
| Registration or recovery email | Email keyboard, appropriate email autofill, editable value | “Enter the email address you want to use.” |
| Current password | `current-password`, reveal control and password manager support | “Enter your password.” |
| New password | `new-password`, generation support and real requirements | “Your password still needs {remainingRequirement}.” |
| One-time email or MFA code | Text input, `one-time-code` where applicable, numeric keyboard only for digits | “Enter the {length}-digit code from your email.” |
| Device code | One text field. Use the character set shown by the device. Support paste and editing | “Enter the complete code shown on your device.” |

## 6. Email verification and token validation

### 6.1 Verification by code

**Heading** · “Verify your email”  
**Instruction** · “Enter the code sent to {maskedEmail}.” Use the destination only when it is safe and confirmed.  
**Actions** · “Verify email”, “Send a new code”, “Change email” and an appropriate exit.

- Give the code one accessible name. One field may look grouped. Support full paste, selection, deletion, correction in the middle and autofill. Preserve leading zeros. Accept separators only as supported by the product.
- Present incomplete input, an unaccepted code, an expired code and a delivery problem as separate actionable states when the service can safely distinguish them.
- Announce a resend after it succeeds. If an earlier code becomes unusable, say “Use the most recent code.” Display a resend time only when supplied. Offer a correction path for the address.
- Confirm “Email verified” only after verification. Continue to sign-in, another check or the pending task according to the actual session. Never use an email code as a device code.

### 6.2 Verification by link

| State | Visible UI | Next step |
|---|---|---|
| Opening | “Checking your verification link…” | Keep the page stable and wait for the result |
| Action required | “Verify your email” with the intended masked identity where allowed | “Verify email” |
| Verified | “Email verified.” | Resume the intended task or sign in |
| Link expired or unusable | “This link is no longer available.” | Request a new verification link or return to sign-in |
| Already verified | “Your email is already verified.” Only show with confirmed authority to disclose it | Continue without repeating verification |
| Different account active | “Use the account that requested this verification.” | Switch account or leave |
| Offline or uncertain | “We couldn’t confirm your email yet.” | Check status before repeating the action |

Keep link credentials out of visible titles, help text, error details and mock screenshots. A password-reset link always opens its own purpose-specific flow. A device link opens a request to review.

## 7. Forgot password and reset

| Step | Screen and copy | Actions and focus |
|---|---|---|
| Request | “Forgot your password?” and one email field. Bring forward an email just entered in this flow | “Send reset link” and “Back to sign in” |
| Acknowledgment | “Check your email. If this address can receive a reset link, we’ll send one.” | Focus the heading. Offer “Use another email”, resend when available and sign-in |
| Link check | “Checking your reset link…” | Wait for a valid recovery state before accepting a new password |
| Choose | “Choose a new password” with real requirements, reveal and manager support | “Save new password” |
| Complete | “Password changed. Sign in with your new password.” | “Sign in” opens a fresh sign-in step |
| Unusable link | “This reset link is no longer available.” | “Request a new link” |
| Uncertain submission | “We couldn’t confirm the password change.” | Offer a status check if supported, sign-in or a fresh recovery path |

**Required** · Keep the public acknowledgment and its available choices consistent across account existence and provider types. A general “Continue with Google” option can remain available to everyone. Say that a message was delivered only if delivery is actually known.

**Cross-device behavior** · Opening a link in a new browser must work without the old modal. The original request screen may offer “Back to sign in”. If a previous pairing request has expired during recovery, send the person back to the initiating device for a fresh code.

## 8. Google authentication

### 8.1 Offer and handoff

- Use the Google-rendered button or an approved asset and wording. “Continue with Google” fits both entry and registration when both are supported. Choose an approved surface for the current theme. Keep the Google mark intact and the option at least as prominent as other third-party providers.
- Start the provider flow only after a deliberate choice. Do not validate unrelated local password fields. Explain any separate product terms and whether a new account can be created.
- The provider owns account selection, Google credentials and provider consent. The product owns the entry, waiting state, callback, product-specific checks and the final destination. Never reproduce a Google password form inside the application.
- During a popup, allow the provider window to receive focus. In a redirect, preserve the valid intent. On return, show “Finishing sign-in…” only while the result is pending.
- Resolve the returned account, any required product terms, email verification or MFA, and the pending task. Do not silently merge accounts based on matching email text. Account linking needs its own proof and explicit decision.

### 8.2 Outcomes to design

| Outcome | Suggested message | Recovery or next action |
|---|---|---|
| Popup closed or consent canceled | “Google sign-in was canceled.” | Restore the provider button and focus. Keep the email method available |
| Popup blocked | “The sign-in window couldn’t open.” | Retry from a user action, use the supported same-tab option or choose email |
| Provider unavailable | “Google sign-in is unavailable right now.” | Keep the local form usable and provide a retry |
| Return unresolved | “We couldn’t finish signing you in.” | Offer a fresh attempt. Avoid a redirect loop |
| Account needs another check | The title of that check | Continue through the product’s verified flow |
| Existing account requires linking | “Confirm your existing sign-in method to connect Google.” Only after an appropriate identity check | Verify the existing account, explain the link and allow cancellation |
| Wrong account for pairing | “Review the account before you pair.” | “Use another account” returns to an account choice and a fresh review |
| Successful return | The intended product screen or “Pair this device?” | Require explicit device approval if pairing is pending |

**Modal detail** · On provider cancellation, return to the invoking control inside the existing modal. When a redirect replaces the entire document, restore an equivalent standalone screen if the original context is no longer available. A canceled attempt must not reopen itself.

## 9. Device pairing by URL and code

This is the reference flow for **token validation and pairing**. The initiating device might be a desktop app, terminal or shared display. The browser is where the person checks the account and decides whether to grant access.

### 9.1 Two surfaces and one request

| Step | Initiating device | Browser |
|---|---|---|
| P1 · Start | “Pair this device”. Display the official URL, human-readable code, validity if known and Cancel | The person types or opens the URL |
| P2 · Enter | Keep the same code visible while waiting | Ask for the code immediately. Explain where to find it and why it is needed |
| P3 · Check | Remain pending | “Check code” checks the request. A valid code can lead to account verification or review |
| P4 · Identify | Remain pending | If signed out, offer email, registration and Google. Complete email verification or MFA when required |
| P5 · Review | Keep the request recognizable | Show account, device or app, code, access requested and the choice to pair or decline |
| P6 · Decide | Wait for a decision | “Pair device” or “Decline”. During submission, prevent duplicate decisions |
| P7 · Await connection | Complete the connection or report a known fault | “Pairing approved. Return to your device to finish.” Offer a status check when available |
| P8 · Complete | “Device connected” once the device has confirmation | Show “Device connected” only when the browser also has confirmation. Otherwise retain the approval message |

A project that requires sign-in before checking the request can collect the code first, explain “Sign in to check this code” and resume the valid request afterward. Reveal account-bound details only at the appropriate point.

### 9.2 Worked example · Manual URL and code

| Screen | Example copy |
|---|---|
| Desktop app | **Pair this device** · On your phone or computer, open `https://pliego.example/pair`. Enter **K7MP-Q4TX**. Keep this screen open. |
| Browser at the typed address | **Enter your device code** · Use the code shown on the device you want to connect. Only enter a code from a device you control. |
| Field and action | **Device code** · Check code |
| Browser with no session | **Sign in to review this device** · Choose Google or email. If you need an account, choose Create account. |
| Review | **Pair this device?** · **Account** alex@example.com · **App** Pliego Desktop · **Device** Studio Mac · **Code** K7MP-Q4TX · **Access** View invoices in North Studio. |
| Decision | **Pair device** · **Decline** · **Use another account** |
| Approval | **Pairing approved** · Return to Pliego Desktop to finish connecting. |
| Final device state | **Device connected** · You can now view invoices in North Studio. |

The address, code format, account, permission and device label above are illustrative. The product supplies the official origin, accepted characters, duration, organization, device information and real access description.

### 9.3 URL entry variants

- **Manual browser entry is the baseline.** Display a readable first-party URL and the code together on the initiating device. Provide copy controls where supported. The user enters the URL in the browser address bar and sees the code prompt immediately.
- **If the product asks for a workspace URL first**, show “Workspace URL”, an example such as `north.pliego.example` and “Continue”. Show the recognized service and workspace before credentials or code entry. An unsupported address gets “Check your workspace address” and a way to edit it. Never send credentials to an unrecognized destination.
- **A direct or scanned link can prefill a request.** Preserve an ordinary URL and manual entry. Ask the person to compare the displayed code with the initiating device, review the account and access, and explicitly approve or decline.
- **Accessible alternatives** · Support whole-code paste, easy copying where available, and an alternative to manual cross-device transcription such as an accessible handoff link. Retain the same account review and approval. Do not make scanning a QR code the only path.

### 9.4 Review and decision

1. Display the confirmed account and organization. Provide “Use another account” before the decision. After switching, show the review again with updated permissions.
2. Identify the requesting app and device using trustworthy details. If a friendly device name is unavailable, tell the person what is known. Never invent a location, a device identity or a safety badge.
3. Show the short matching code where appropriate for this active request. State the practical action the device can perform in plain language. If access cannot be explained reliably, stop the decision and provide a safe exit.
4. Put the warning next to the choice. “Only pair a device you control. If someone sent you this code, decline.” Keep Decline clearly visible and operable.
5. Give the review heading initial focus. Completing a field, pressing Enter in the code form, returning from Google, opening a link or receiving a delayed callback must never press “Pair device”.
6. Clear spent codes from completed views. State which device needs attention next. When supported, provide “Manage connected devices” with a way to disconnect a device later.

### 9.5 Exception and recovery matrix

| Observed state | Browser response | Initiating device or next step |
|---|---|---|
| Partial or malformed code | “Enter the complete code shown on your device.” Keep the caret and editable text | Keep the current code visible |
| Request cannot be matched | “We couldn’t match that code. Check it on your device.” | Correct the input. Avoid revealing another person’s request |
| Expired or replaced code | “This code is no longer active.” | Get a new code on the initiating device, then enter it in the browser |
| Already used | “This code can’t be used again.” | Check the initiating device. Show a completed result only if independently confirmed |
| Too many attempts | “Please wait before checking another code.” Show an accurate retry time if known | Explain how to resume. Do not reset the wait on visual refresh |
| Signed out or session expired | “Sign in to continue pairing.” | Resume a valid request and recheck it before review |
| Account cannot grant access | Explain the restriction after identity is established | Switch account, seek appropriate help or decline |
| Wrong or unfamiliar device | Keep “Decline” visible. Never encourage approval | Report the decline only after confirmation |
| Request canceled on device | “Pairing was canceled on the other device.” | Remove approval controls and offer a fresh start |
| Approval sent, result uncertain | “We couldn’t confirm your decision.” | Check status or inspect the device. Avoid blindly sending another approval |
| Approved, device still offline | “Pairing approved. Waiting for your device.” | Reconnect the initiating device. A status check is distinct from a new request |
| Pending request expired during Google or MFA | “This pairing request expired while you were signing in.” | Keep the actual account state and request a fresh device code |
| Browser closed during review | Closing alone does not confirm a denial | Device stays pending until a real outcome, cancellation or expiry |
| Another tab decided first | Reflect the confirmed outcome and retire stale controls | Show the same terminal state on both surfaces when known |

**Important distinction** · “Send a new code” belongs to an eligible email or message challenge. For this pairing design, a new code originates on the initiating device. Give the person the correct instruction for the current channel.

## 10. MFA and alternate access

**Conditional** · Render only the factors, recovery options and remembered-device choices actually available to the account.

| Method | Screen instruction | Controls |
|---|---|---|
| Authenticator app | “Enter the current code from your authenticator app.” | Verify, use another method, return to sign-in. There is no resend action for an app-generated code |
| Email or message | “Enter the code sent to {maskedDestination}.” | Verify, resend when available, choose another method |
| Recovery code | “Enter one of your unused recovery codes.” | Verify recovery code, choose another method |
| Device or passkey prompt | Explain the system prompt in the product’s own words | Continue, retry after cancellation, choose another method |
| No usable factor | “Can’t access your verification method?” | Offer the supported recovery or help path without promising an automatic bypass |

Keep the method and its source explicit. Preserve the active intent through a method change, discard the previous factor’s input and return focus to the new heading. A successful MFA challenge can lead to a pairing review. Remembering a browser for future sign-ins is a separate choice from granting a different device access.

---

> Continues in [`PLAYBOOK_AUTH_UI_UX_PART2-codex.md`](PLAYBOOK_AUTH_UI_UX_PART2-codex.md).
