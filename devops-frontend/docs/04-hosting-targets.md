# 04 - Hosting Targets

The kit ships three host recipes. The contract they all satisfy is the same;
the recipes are expressions of it.

## The portable contract

Every host must provide these seven things
(`PLAYBOOK_DEVOPS_FRONTEND.md` section 4.1):

1. Serve `dist/` over HTTPS with HTTP/2 or better, with Brotli or gzip.
2. **SPA fallback**: an unknown **non-file** path returns `index.html` with
   **200**. An API path or a path with a file extension never falls back.
3. The header and cache rules per path class, as stated in
   `public/_headers`.
4. **Atomic, versioned releases** with instant rollback. The previous
   versions stay reachable.
5. **Preview environments** per pull request.
6. Custom domains with managed TLS, and a WAF available.
7. Exportable logs and metrics, and a deployment through OIDC-authenticated
   CI.

## The selection matrix

| Host                             | Best for                                 | Rollback                        | Previews           |
| -------------------------------- | ---------------------------------------- | ------------------------------- | ------------------ |
| Cloudflare Workers static assets | The global-edge default                  | Versioned uploads, gradual      | Per version        |
| AWS S3 + CloudFront              | AWS shops, fine-grained control, WAF     | Versioned prefixes, origin path | Per prefix         |
| GCP Firebase Hosting             | GCP shops, simple SPA                    | Releases with rollback          | Preview channels   |
| Azure Static Web Apps            | Azure shops                              | Environment slots               | PR environments    |
| Netlify / Vercel                 | Teams already invested                   | Deploy history, promote         | Deploy previews    |
| Nginx on Kubernetes              | Air-gapped, uniform ops with the backend | Digest-pinned images, canary    | Preview namespaces |

## The recipes in this kit

### Cloudflare Workers static assets

`deploy/cloudflare/wrangler.jsonc`. `assets.directory` points at `./dist`,
`not_found_handling` is `single-page-application`, `preview_urls` and
`observability` are on, and a custom domain route is declared.

The rollout is a **version upload**, a smoke test against the version's
preview URL, then a **gradual deploy** to 100%. A rollback deploys the
previous version back to 100%.

### AWS S3 + CloudFront

`deploy/aws/main.tf`. A **private** bucket with public access blocked,
encryption and versioning; CloudFront with **Origin Access Control**; a
response-headers policy carrying the security headers; two cache policies
(immutable for `assets/*`, revalidate for the entrypoints); a viewer-request
CloudFront Function for the SPA rewrite; and a WAF association.

The active release is selected by the origin path, so switching is an IaC
apply and rollback is an IaC apply back.

The SPA rewrite function only rewrites a path **without** a file extension.
A path with an extension is a real 404 - a blanket rewrite would hide broken
asset links.

### Self-hosted Nginx

`deploy/nginx/Dockerfile` and `deploy/nginx/nginx.conf`. The image is
`nginx-unprivileged`, runs as UID 101, has no shell, and assumes a read-only
root filesystem. The server block listens on 8080, compresses, sets the
security headers, serves `/assets/` immutable, keeps `index.html` and
`config.json` revalidated, and falls back only for non-file paths.

**The base image digest is a placeholder.** Pin the digest you test against
before shipping; a floating tag turns a reproducible release into a moving
target.

## Ports the kit does not ship

Firebase Hosting, GCP Cloud Storage + HTTPS Load Balancer, Azure, Netlify and
Vercel are covered by the playbook's section 4.5 and 4.7 and by their
official documentation. The kit does not ship those recipes, because a
sketch that drifts silently is worse than a pointer.

## The portability rule

**No host feature in application code.** `src/` never imports a host SDK and
never hardcodes a host URL. The host recipe lives in `deploy/` and is
applied by the host, not by the bundle. This is rule 9 of the playbook and
it has two machine checks: the ESLint restricted-imports wall in
`eslint.config.mjs` and the architecture test in
`tests/architecture/host-portability.test.ts`.

## See also

- [Security Headers](06-security-headers.md)
- [Release & Rollout](08-release-and-rollout.md)
- [Deploy Automation](11-deploy-automation.md)
