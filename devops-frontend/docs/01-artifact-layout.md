# 01 - Artifact Layout

The `dist/` tree is the contract. Every host, every cache rule and every
smoke probe in this kit assumes this layout. Change it and you change the
contract.

## The tree

```text
dist/
├── index.html                    # the entrypoint; no-cache; references the hashed assets
├── assets/                       # content-hashed JS/CSS; immutable for a year
│   ├── main-<hash>.js
│   └── main-<hash>.css
├── config.json                   # the runtime config; rendered per environment; no-cache
├── version.json                  # {version, commit, builtAt, assetsManifest, minApi}; no-cache
├── _headers                      # the canonical host-portable header and cache policy
├── _redirects                    # canonical redirects (NOT the SPA fallback)
├── robots.txt                    # the indexing policy
├── .well-known/
│   └── security.txt              # RFC 9116 vulnerability disclosure policy
├── checksums.sha256              # one sha256 line per file; written by the seal
└── sbom.cdx.json                 # the CycloneDX SBOM; written by the seal
```

## What is hashed, what is revalidated

| Path                               | Cache-Control                          | Why                                       |
| ---------------------------------- | -------------------------------------- | ----------------------------------------- |
| `/assets/*`                        | `public, max-age=31536000, immutable`  | The name changes when the content changes |
| `/index.html`                      | `no-cache, max-age=0, must-revalidate` | The pointer to the current assets         |
| `/config.json`                     | `no-cache, max-age=0, must-revalidate` | The pointer to the environment            |
| `/version.json`                    | `no-cache, max-age=0, must-revalidate` | The pointer to the current release        |
| `/robots.txt`                      | `public, max-age=3600`                 | Rarely changes, cheap to revalidate       |
| `/.well-known/*`                   | `public, max-age=3600`                 | Same                                      |
| `/admin/*`, `/app/*`, `/partner/*` | `no-store` + `X-Robots-Tag: noindex`   | Private surfaces                          |

The rule in one line: **hashed means immutable, mutable means
revalidated.** A hashed asset with a mutable header wastes the CDN; a
mutable file with an immutable header strands the user on an old shell.

## Baked versus generated

| File               | Baked at build time | Generated at deploy time | Written by                            |
| ------------------ | ------------------- | ------------------------ | ------------------------------------- |
| `index.html`       | yes                 | no                       | `vite build`                          |
| `assets/*`         | yes                 | no                       | `vite build`                          |
| `config.json`      | no                  | yes                      | `scripts/render-config.sh`            |
| `version.json`     | no                  | yes                      | `scripts/seal-dist.sh`                |
| `checksums.sha256` | no                  | yes                      | `scripts/seal-dist.sh`                |
| `sbom.cdx.json`    | no                  | yes                      | `scripts/seal-dist.sh`                |
| `_headers`         | yes                 | no                       | `public/_headers` copied by the build |

`config.template.json` lives in the repository, NOT in `public/`. A template
in `public/` would be copied into `dist/` by the build and baked into every
environment - the exact thing the contract forbids.

## The `_headers` file

`public/_headers` is the **canonical** policy. Cloudflare and Netlify read
it verbatim; the Nginx recipe and the CloudFront response-headers policy
express the same rules natively. When the two diverge, the canonical file is
the contract and the recipe is the bug.

It carries the cache policy per path class and the security headers:
HSTS, `X-Content-Type-Options`, `Referrer-Policy`, `Permissions-Policy`, the
CSP, and the `noindex` rules for the private areas.

## The `_redirects` file

Canonical redirects only (for example `www` to the apex). The **SPA fallback
is not here**: it is the host's single-page-application mode
(`not_found_handling: "single-page-application"` in the Cloudflare recipe,
the viewer-request CloudFront Function in the AWS recipe, `try_files $uri
/index.html` in the Nginx recipe). A blanket redirect here would turn a real
404 into a 200 and hide broken asset links.

## What must never be published

- A **source map**. The maps are generated, uploaded privately to the error
  tracker with the release name, and kept out of the published directory.
- A **source file**, a `.env`, a test fixture, an editor backup.
- A **secret**. The seal scans `dist/` and fails closed; see
  [02 - Build & Seal](02-build-and-seal.md).

## Where the rules live

| Topic                         | File                                              |
| ----------------------------- | ------------------------------------------------- |
| The canonical policy          | [`public/_headers`](../public/_headers)           |
| The canonical redirects       | [`public/_redirects`](../public/_redirects)       |
| The indexing policy           | [`public/robots.txt`](../public/robots.txt)       |
| The config source             | [`config.template.json`](../config.template.json) |
| The seal that writes the rest | [`scripts/seal-dist.sh`](../scripts/seal-dist.sh) |
