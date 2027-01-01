# 03 - Runtime Config

The runtime config is the one thing that differs between environments. It is
a **public** file: fetched by every browser, served `no-cache`, and
therefore readable by anyone.

## The path

```text
config.template.json          the source, in the repository
   │                          (NOT in public/ - it must never be baked)
   │  scripts/render-config.sh <environment>
   ▼
dist/config.json              the rendered file, per environment
   │                          served no-cache
   │  fetch("/config.json", {cache: "no-store"})
   ▼
src/config.ts                 the strict parser
   │
   ▼
src/main.ts                   mount, or a readable error state
```

## The schema

```json
{
  "apiBaseUrl": "https://api.example.com",
  "realtimeUrl": "wss://realtime.example.com",
  "flagsUrl": "https://api.example.com/flags",
  "tenantBranding": "default",
  "sentryPublicDsn": "",
  "build": { "version": "1.9.0", "commit": "abc1234" }
}
```

Every field is non-secret by construction: public URLs, a public identifier
and the build identity. `sentryPublicDsn` is a **public** DSN - the kind
that is safe in a browser; a private key in that field is a BLOCK.

## Strictness

The parser in `src/config.ts` is strict on purpose:

- an **unknown key** is an error, not something to ignore. A typo in the
  template must fail the boot loudly instead of silently disabling a
  feature;
- a **missing or empty required field** is an error;
- a **secret-shaped value** is refused;
- a **non-object** or an **invalid JSON** is an error.

The renderer in `scripts/render-config.sh` applies the same strictness on
the shell side, so a config the renderer accepts is a config the browser
accepts. A divergence between the two is a bug, and the schema-parity test in
`tests/unit/render-config.test.ts` is what keeps them honest: it pins the
template, the renderer's allowed-key list and the parser's key lists against
each other.

## The fail-fast boot

`src/main.ts` fetches the config with `cache: "no-store"`, validates it, and
then does one of two things:

- the config is valid: the shell mounts and the version watcher starts;
- the config is invalid: the shell renders a readable error state with the
  reason, and **nothing mounts**.

A half-configured application is worse than an error message: the user sees
a screen that looks broken but reports nothing.

## The render step

```sh
API_BASE_URL=https://api.example.com \
REALTIME_URL=wss://realtime.example.com \
FLAGS_URL=https://api.example.com/flags \
TENANT_BRANDING=default \
APP_VERSION=1.9.0 \
GIT_COMMIT=abc1234 \
bash scripts/render-config.sh staging
```

The script reads the values from the environment or from
`config/env/<environment>.env` when that file exists. It **fails closed**:

| Condition                                | Result                        |
| ---------------------------------------- | ----------------------------- |
| a required variable is missing           | nonzero exit, no file written |
| a URL is not absolute                    | nonzero exit, no file written |
| a value looks like a secret              | nonzero exit, no file written |
| the rendered file is not valid JSON      | nonzero exit, no file written |
| the rendered file carries an unknown key | nonzero exit, no file written |

Failing closed matters: a half-rendered config that the host serves is worse
than a failed deploy, because the failure surfaces to users instead of to the
pipeline.

## What may and may not live in the config

| May live                     | May not live                          |
| ---------------------------- | ------------------------------------- |
| The API base URL             | An access or refresh token            |
| The realtime endpoint        | A private key                         |
| The feature-flags endpoint   | A database connection string          |
| The tenant brand name        | A cloud credential                    |
| A public error-tracking DSN  | A signed URL or a query-string secret |
| The build version and commit | Personal data                         |

## See also

- [ADR 0001 - Build once, configure at runtime](adr/0001-build-once-configure-at-runtime.md)
- [Artifact Layout](01-artifact-layout.md)
- [Testing & CI](12-testing-and-ci.md)
