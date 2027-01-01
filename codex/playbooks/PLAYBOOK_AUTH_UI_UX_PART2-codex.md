---
id: AUTH_UI_UX_PART2
version: 1.0.0
status: active
last_reviewed: 2026-12-27
review_cadence_days: 30
owner: design-system + frontend + accessibility
depends_on: [AUTH_UI_UX]
---

# PLAYBOOK_AUTH_UI_UX_PART2-codex.md — PLAYBOOK_AUTH_UI_UX-codex.md — Authentication design for React web (part 2)

<!-- Generated from PLAYBOOK_AUTH_UI_UX_PART2.md by generate-playbooks-codex.py. -->

> **Codex CLI** · [Catalog](../README-codex.md) · [Shared source](../../PLAYBOOK_AUTH_UI_UX_PART2.md)
>
> Use `codex-ollama` or `codex-openai`. Route `src/**/auth/**` through `$recon` and record the applicable checks in `$spec-verify`.

> Part 2 of 2. Main entry: [`PLAYBOOK_AUTH_UI_UX-codex.md`](PLAYBOOK_AUTH_UI_UX-codex.md). Covers: 11. Session interruption, logout and device management … 16. Design references.

## 11. Session interruption, logout and device management

| Situation | Required experience |
|---|---|
| Session nearing expiry | Show a truthful warning only when the remaining time is known. Offer “Stay signed in” when supported and a clear exit |
| Session expired | Protect private content. Use “Sign in again” and identify the recoverable task without exposing sensitive details |
| Additional verification for one action | Explain the reason, request the approved check, then return to the original decision |
| Return with a different account | Re-evaluate access and open a safe destination. Do not expose the first account’s work |
| Sign out | Label the scope, such as “Sign out of this browser”. Confirm when scope or data loss is consequential. Clear private content after sign-out |
| Sign-out uncertain | “We couldn’t confirm sign-out.” Keep private content protected and offer a retry or a reliable status path |
| Connected devices, when supported | Identify the selected device and its access. Explain what “Disconnect device” will change, confirm the action and show the actual outcome |

Signing out of the browser and disconnecting a previously paired device can have different effects. Describe the actual scope. Do not promise to terminate a provider session or all other devices without confirmation.

## 12. State and content standards

| State | Presentation | Behavior |
|---|---|---|
| Ready | Visible purpose, labels and next action | Allow typing, paste, keyboard and password manager completion |
| Field invalid | Text with a specific correction, linked to its field | Validate on blur or submit. Recheck after correction |
| Multiple errors | A compact summary above the form with links to fields | Focus the summary after failed submission. For a single field, focus the field and announce its error |
| Pending | Stable action area and a task-specific label such as “Checking code…” | Prevent duplicate requests and announce progress once |
| Confirmed | Accurate heading and persistent next step | Focus the heading or destination. Keep cross-device instructions available |
| Offline | “You’re offline. Reconnect to continue.” | Preserve harmless context and allow a deliberate retry |
| Uncertain | Say exactly what could not be confirmed | Check the current state before repeating a consequential action |
| Temporarily unavailable | Show a verified wait if provided, or a neutral retry instruction | Keep supported alternatives available and announce when retry becomes possible |
| Denied or restricted | Explain a safe next step without exposing account existence | Offer account switch, help or exit when appropriate |
| Canceled | Identify which step ended | Return to the last useful step and restore focus |

### 12.1 Content rules

- Use “Sign in” as a verb, “sign-in” as a modifier and “Create account” for registration. Keep terms consistent across pages, modal, transactional messages and device screens.
- Prefer “Check code” for a pairing lookup, “Verify email” for account verification and “Pair device” for authorization. Avoid an ambiguous “Validate token” or “Continue” at a consequential step.
- Provide specific format help before submission and neutral public account feedback afterward. Expose only safe diagnostic references intended for support. Never display raw provider exceptions, session credentials or internal error payloads.
- Never use an unverified delivery time, success message, duration or remaining-attempt count. An expired challenge should have a visible next action. Inline text must survive longer than a transient toast.
- In new tabs and transactional messages, identify the service, purpose, intended action and available help. Explain what to do if the request was unexpected. Do not ask people to forward a code to support.

## 13. Responsive design, accessibility and localization

The parent playbook targets **WCAG 2.2 AA**. The following checks apply to every step, including provider return, recovery, pairing and dismissal.

- **Layout** · Check 320 CSS px reflow, 200% text resize, short landscape screens, safe areas, text spacing and the open mobile keyboard. All fields, errors, decision controls and exits remain reachable without page-level horizontal scrolling.
- **Contrast** · Use at least 4.5:1 for normal text, 3:1 for large text and 3:1 for necessary non-text control and state cues. Apply a project focus treatment with at least 3:1 against adjacent colors. Never rely on color alone.
- **Input** · Aim for 44 × 44 CSS px or larger touch areas. Use the parent project’s 24 × 24 CSS px floor for standalone controls. Keep Show, Hide, Close, Resend and alternate methods usable without precision gestures.
- **Accessible authentication** · Allow password managers, autofill and paste across all steps. Avoid memory puzzles, forced transcription, split fields that reject a full paste and drag-only verification. Provide an accessible option when the default challenge cannot be completed with these aids.
- **Structure** · Use native controls, visible labels, one clear task heading and logical reading order. Programmatically associate help and errors with the input. Announce meaningful progress without restarting the announcement on each keystroke.
- **Focus** · Keep the focus indicator visible in light, dark and forced colors. Test Shift+Tab, Enter, Space, Escape and browser Back. No restored focus may land behind an open overlay or on an obsolete approval.
- **Localization** · Write complete English messages in the page resources. Localize labels, names, status, errors and timing together. Test 30–40% expansion and supported right-to-left layouts. Isolate codes, URLs and addresses so their character order is preserved.
- **Failure tolerance** · A slow brand asset or provider must leave the local task readable. Reserve space for controls. Support reduced motion. Disable decorative movement for people who request it. Avoid moving the active button as a provider loads.

## 14. React surface map

The following names come from the supplied frontend playbooks. They describe UI ownership only. Matching a reference name does not establish that an implementation exists.

| Referenced surface | UI/UX responsibility | Verify |
|---|---|---|
| `AuthLayout` and `AuthBrandHeader` | Focused page, mark, product context, heading and exit | Brand swaps, keyboard visibility and narrow widths |
| `LoginPage` and `RegisterPage` | Credential entry, provider choice, registration and switches | Managers, paste, generic failure and deliberate submission |
| `ForgotPasswordPage` and `ResetPasswordPage` | Request, acknowledgment, link check, change and sign-in | Unavailable links, new tabs and terminal state |
| `MfaChallengePage` | Method-specific check and alternatives | Correct source, accessible input, expiry and resumption |
| `OAuthProviderButtons` and `SsoCallbackPage` | Google entry, pending return, cancellation and resolution | Popup, redirect, blocked flow and correct continuation |
| `SessionStatusBanner` | Expiry, interrupted task and return | No private background on expiry, clear sign-out scope |
| `AnimatedModal` | Single accessible dialog with step replacement | Focus, dismissal, background, keyboard and reduced motion |

**Proposed additions for the design** · These names identify missing design surfaces in the supplied reference. They are suggestions for handoff and do not prescribe new routes.

| Proposed surface | States to cover |
|---|---|
| `VerifyEmailPage` | Enter code, link check, resend, correction, expired, already verified and verified |
| `DevicePairingPage` | Direct URL, code entry, identity, review, account change, decision, pending, completion and recovery |
| `PairingInstructions` | Initiating device’s official URL, short code, copy, waiting, cancellation and terminal result |
| `AuthDialog` | Same tasks as the standalone pages, with contextual return and a standalone equivalent |
| `ConnectedDevices` | Conditional management, selection, disconnection and confirmed outcome |

Keep visible and accessible text in the existing per-page `{page}_{lang}.json` convention. The supplied English resources include `login_en.json`, `register_en.json`, `forgot-password_en.json`, `reset-password_en.json`, `mfa-challenge_en.json` and `sso-callback_en.json`. Proposed equivalents are `verify-email_en.json` and `device-pairing_en.json`. Reuse existing brand, input, button, feedback and modal primitives.

## 15. Acceptance tests and handoff

Run the core cases in A, B and C at wide and narrow sizes. For a link launched outside a modal, test the independent page and the route back. Mark each result **Pass**, **Needs work**, **Not run** or **Not applicable** with the reason. The visual guide illustrates the intended behavior. Record test results separately against the working product.

| ID | Walkthrough | Observable pass condition |
|---|---|---|
| A01 | Sign in with saved credentials and return to an interrupted task | The intended task resumes once, with no automatic consequential action |
| A02 | Enter a malformed email, then submit rejected credentials | The first error explains format. The second protects account privacy |
| A03 | Register, correct an input, verify the email and continue | All states are reachable. The product distinguishes created, verified and signed in |
| A04 | Request recovery, open the reset link in another browser, save a new password | The independent page works and leads to fresh sign-in |
| A05 | Open a used or expired verification or reset link | The correct purpose and recovery action are visible |
| A06 | Start Google from login and registration. Cancel, retry and return | Local fields never block Google. Focus and intent return correctly |
| A07 | Complete Google with a pending challenge | The required check appears before the final destination |
| A08 | Type the pairing URL while signed out. Paste the code, sign in and complete MFA | The same valid request reappears for review. No device has been approved yet |
| A09 | Open pairing while signed in to the wrong account | Switching returns to review and shows the selected account and permissions |
| A10 | Enter a partial, invalid, expired, replaced or already used code | The response offers the right correction or a fresh code on the initiating device |
| A11 | Decline, close and cancel in separate runs | The product distinguishes an explicit decline, local dismissal and confirmed cancellation |
| A12 | Approve while the initiating device goes offline | Approval and actual connection are separate. Retry checks status without repeating approval |
| A13 | Open two tabs, let a request expire during Google or complete it in the other tab | Stale controls cannot authorize the request. The actual outcome is shown |
| A14 | Move through modal steps, dismiss, return by Back, then open a link with no background | There is one dialog at a time, focus is restored, and direct entry works |
| A15 | Expire a session, reauthenticate as another account, then sign out | Private work stays with its owner and the sign-out scope is clear |
| A16 | Complete each core journey with keyboard, screen reader, touch, zoom, long copy and reduced motion | Every prompt, choice, error and outcome is perceivable and operable |

### 15.1 Review checklist

- [ ] Login, registration, recovery, Google, account verification and pairing are reachable in every presentation.
- [ ] The main task, account context, consequence and exit are visible at the relevant step.
- [ ] The code’s source is named. Email, recovery, MFA and device codes cannot be confused.
- [ ] The direct pairing URL prompts for a code and supports signed-in and signed-out journeys.
- [ ] Code lookup, identity verification, device approval and connection confirmation remain distinct.
- [ ] No credential or provider return automatically grants a device access.
- [ ] Forms allow autofill, password managers, paste, correction, recovery and explicit submission.
- [ ] The user can decline, change account or stop. Unknown results never appear as success.
- [ ] Modal focus, scroll, dismissal, standalone return and provider interruption have been tested.
- [ ] Review at 320, 390, 768, 1024 and 1440 CSS px plus intermediate widths, short screens and the open keyboard.
- [ ] English labels, errors, helper text, confirmations and accessible names have been reviewed together.
- [ ] Screenshots and demonstrations contain only fictional identities and inactive sample codes.

### 15.2 Reusable design brief

> Design the React web auth experience for **[product]**, using **[centered page / branded split page / contextual modal]**. A person starts at **[origin]** and intends to **[task]**. Keep the product identity, existing web primitives and English interface language consistent.
>
> Provide login, registration, forgot and reset password, Google sign-in and return, email verification, relevant MFA and URL-based device pairing. Show both the initiating device and the approving browser. Cover signed-in, signed-out and wrong-account entry. Separate code lookup, account checks, review, explicit approval or decline, and confirmed connection.
>
> Show desktop and mobile layouts, focus order, keyboard behavior, errors, waiting, expiry, cancellation, recovery and return. Use approved provider controls and fictional data. Mark assumptions, unsupported options and tests still to run. Avoid inventing backend capabilities, code formats, timeouts or permissions.

## 16. Design references

- [IETF RFC 8628, §§3.3–3.3.1 and 5.4](https://www.rfc-editor.org/rfc/rfc8628.html#section-3.3) · Device interaction, code comparison and recognition of unexpected pairing requests.
- [Google Identity branding guidelines](https://developers.google.com/identity/branding-guidelines) and [web button guidance](https://developers.google.com/identity/gsi/web/guides/display-button) · Provider-owned branding, entry and return modes.
- [OWASP Authentication Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Authentication_Cheat_Sheet.html#authentication-and-error-messages) and [Forgot Password Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Forgot_Password_Cheat_Sheet.html) · Public account feedback and recovery behavior.
- [W3C Accessible Authentication (Minimum)](https://www.w3.org/WAI/WCAG22/Understanding/accessible-authentication-minimum.html) and [WAI-ARIA modal dialog pattern](https://www.w3.org/WAI/ARIA/apg/patterns/dialog-modal/) · Accessible input, focus management and dismissal.
