---
paths:
  - "src/**"
  - "public/**"
  - "scripts/**"
  - "index.html"
  - ".env*"
---

# Security rules

Binding (read before editing here): `PLAYBOOK_SECURITY.md`.

- This is a client SPA: there is no client-side authorization. Do not invent a
  client-side permission check as a security boundary; a hidden button is UX,
  the API must still reject the request.
- No secret, token or credential in source, scripts, docs, prompts, generated
  assets, logs or a test fixture. `.env` files are never read or committed.
- React escapes text by default. `dangerouslySetInnerHTML` is a reviewed
  exception with a sanitizer and a comment naming the trust boundary. No
  `eval`/`new Function` anywhere.
- Validate URLs before rendering them: allowlist schemes (`https:`, `mailto:`,
  relative) at the boundary; a `javascript:` or `data:` URL in an `href`/`src`
  is script execution.
- New external assets are fetched from an explicit, reviewed origin; no remote
  script or stylesheet injected at runtime. CSP has no
  `unsafe-inline`/`unsafe-eval` in production.
- Never weaken a check, lint rule or deploy guard to make a change pass.
