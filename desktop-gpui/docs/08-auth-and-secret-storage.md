# 08 — Auth and secret storage

The authentication flows, the OS keyring, and the redaction rules.

Playbook: `PLAYBOOK_DESKTOP_GPUI.md` §9.

## The flows

### The interactive flow (PKCE)

```text
the user clicks "sign in"
  │  the app opens the system browser with the PKCE challenge
  ▼
the browser
  │  the user authenticates with the identity provider
  ▼
the loopback listener
  │  the provider redirects to http://127.0.0.1:<port>/callback
  │  the app validates the state and the PKCE verifier
  ▼
the app
  │  exchanges the code for the tokens
  ▼
the OS keyring
```

The **PKCE verifier never leaves the app**, and the `state` parameter
binds the callback to the request that started it. A callback with a
mismatched `state` is rejected — that is what stops an attacker from
injecting their own authorization code.

### The device-code flow

For a machine with no usable browser — a headless server, a locked-down
corporate desktop. The app shows a short code and a URL; the user enters
them on another device; the app polls the token endpoint.

The poll is bounded and backs off. An unbounded poll against the identity
provider is a self-inflicted DoS.

### The refresh

The refresh token is rotated on every use. A refresh token that is reused
after rotation is treated as a compromise: the session is invalidated and
the user re-authenticates.

## The session

The session state lives in the view-model:

```text
Unauthenticated  → the sign-in surface
Authenticating   → the in-progress state
Authenticated    → the app shell
Expired          → the re-authentication surface, with the reason
Revoked          → the signed-out surface, with the reason
```

The state is explicit so the UI can say *why* the user is looking at the
sign-in surface: the session expired, or it was revoked by an
administrator, or the device was de-provisioned.

## The token handling rules

- **The token lives in the OS keyring.** macOS Keychain, the Linux Secret
  Service, the Windows Credential Manager. Never in a config file, never
  in an environment variable that outlives the process, never in a log.
- **The token is attached in exactly one place** — the SDK client's request
  builder. It never reaches a view, a view-model, a crash report or a
  telemetry event.
- **The token never reaches a URL.** It goes in the `Authorization`
  header. A token in a query string lands in every proxy log between the
  app and the server.
- **The refresh token is never written to disk by the app.** The keyring
  writes it; the app asks for it.

## The degraded mode

A desktop without a keyring daemon — a minimal Linux session, a
container — must still run. The store reports its **capability**:

```text
KeyringCapability::Available
KeyringCapability::Unavailable(reason)
```

When the keyring is unavailable, the app does **not** silently write the
token to a file. The options are: the user re-authenticates each launch,
or the session lives in memory only. Both are visible to the user and in
the diagnostics bundle.

## The redaction rules

Redaction happens at the **boundary** — in the telemetry subscriber and in
the log formatter — not at each call site. A call site that forgets to
redact is a leak.

| Redacted | Not redacted |
|----------|--------------|
| the access and the refresh token | the error code |
| the password | the correlation id |
| the personal identifiers | the endpoint path |
| the request and the response bodies | the HTTP status |
| the cookie and the session header | the retry count |
| the file paths that identify a user | the timing |

The diagnostics bundle is redacted with the same rules, so a support
bundle can be attached to a ticket without a second review.

## What the app never does

- It never stores a password.
- It never displays a token, not even in a debug panel.
- It never sends a token to a host outside the allowlist.
- It never logs the request headers verbatim.
