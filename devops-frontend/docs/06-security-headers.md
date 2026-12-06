# 06 - Security Headers

The canonical policy is `public/_headers`. Each host recipe expresses the
same rules natively. The rules are restrictions, not suggestions.

## The header set

| Control                | Value                                                                                                                                                                                                                        |
| ---------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **CSP**                | `default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self' data:; font-src 'self'; connect-src 'self' https://api.example.com; frame-ancestors 'none'; base-uri 'none'; form-action 'self'; object-src 'none'` |
| **HSTS**               | `max-age=31536000; includeSubDomains` - preload only after every subdomain is verified                                                                                                                                       |
| **nosniff**            | `X-Content-Type-Options: nosniff`                                                                                                                                                                                            |
| **Referrer-Policy**    | `strict-origin-when-cross-origin`                                                                                                                                                                                            |
| **Permissions-Policy** | `camera=(), microphone=(), geolocation=(), payment=()`                                                                                                                                                                       |
| **COOP / CORP / COEP** | Only when cross-origin isolation is actually required. Never by default.                                                                                                                                                     |
| **noindex**            | `X-Robots-Tag: noindex, nofollow` on `/admin/*`, `/app/*`, `/partner/*`                                                                                                                                                      |

## The CSP is derived, not typed

Every source in the policy must map to a resource the application actually
loads. A source the app does not need is a permission granted to an
attacker as well.

- `connect-src` carries exactly the origins the application talks to: the API,
  the realtime endpoint and the telemetry sink. The canonical file ships a
  placeholder (`https://api.example.com`); a consumer whose CSP must vary per
  environment renders it into the **host's native header policy**, not into
  the canonical file, and keeps the two in step.
- `script-src 'self'` and nothing else: the shell has **no inline script**,
  so `unsafe-inline` is never needed. `unsafe-eval` is never needed either.
- `style-src 'self'`: the stylesheet is a file, not an inline block.

`/csp-review` checks a CSP change against the resources the repository
actually loads and reports the unnecessary sources and the missing ones.

## The blast radius

The headers apply to **every document the host serves, on every navigation,
for every user**. A change to the CSP is a change to every browser on the
site. It needs a security review, and the change to the canonical file and
to the host recipes must land together.

## The private surfaces

`/admin`, `/app` and `/partner` carry `X-Robots-Tag: noindex, nofollow` and
`Cache-Control: no-store`. `robots.txt` says the same thing for the
crawlers that read it.

**`robots.txt` is not a protection and not a guarantee.** It is a
polite request. The real boundary is that the backend authorizes every
request: `{userType}` never authorizes anything, and a hidden menu is not
security.

## Third-party scripts

Avoid them. If one is needed: a pinned version, an integrity hash, a CSP
entry, and a privacy review (`PLAYBOOK_AUDIT.md` section 13).

## CORS and the edge

CORS is configured on the API with explicit origins, not with a wildcard at
the edge. A wildcard at the edge does not make the API permissive; it just
makes the mistake invisible.

## WAF, bots and DDoS

Managed rules, rate limits on `/api` and the auth endpoints, geo and ASN
rules by policy, and a challenge page that is itself accessible (WCAG). The
WAF belongs to the edge configuration, not to the application.

## Secrets

- **None** in the bundle, in `config.json` or in the edge configuration.
- Edge functions use the platform's secret store.
- `dist/` is scanned by the seal; the scan is pattern-based and its limits
  are stated in [02 - Build & Seal](02-build-and-seal.md).

## security.txt and the CSP reports

`public/.well-known/security.txt` is an RFC 9116 vulnerability disclosure
policy with a placeholder contact and an expiry. Replace both before you
ship: an expired contact is a policy nobody can use.

CSP violation reports are the CSP's own feedback loop. The canonical policy
ships **no `report-uri`**: add a `report-to` endpoint once the consumer has
one, and review the reports weekly. The report endpoint is part of the
policy, not an afterthought.

## See also

- [Hosting Targets](04-hosting-targets.md)
- [Build & Seal](02-build-and-seal.md)
- `PLAYBOOK_SECURITY.md`
