# 11 — Observability

How the CLI tells you what it did, without leaking what it should not.

## The three channels

| Channel | Carries | Lifetime |
| --- | --- | --- |
| **stdout** | the result — data only | the call |
| **stderr** | diagnostics — warnings, progress, the human error | the call |
| **the log** | structured events — what happened, at what level | days, rotated |

A diagnostic belongs on stderr *and* in the log only when it is actionable;
a routine successful call logs one line.

## The correlation id

Every request carries a correlation id, and it appears on the error
envelope (`correlationId`) and in the log line. That is how a user reports
"it failed at 14:03" and an operator finds the exact request.

The id is generated per invocation, never derived from user input, and it
carries no secret.

## Log levels

| Level | Meaning |
| --- | --- |
| `error` | the operation failed; the user needs to act |
| `warn` | the operation succeeded with a caveat |
| `info` | the normal lifecycle (start, mode, duration) |
| `debug` | the decisions, not the payloads |
| `trace` | the fine detail, off by default |

## Redaction

A log line carries a **type and an outcome**, never a payload. The
redaction rules:

- a token, a secret or a credential never reaches a log line;
- an authorization header is redacted before the request is written;
- a file path is redacted to its basename when it may contain a username;
- a user-supplied string is truncated to a bounded length.

The redaction happens **before** the write, not in the formatter — a
formatter-level redaction misses the lines that bypass it.

## Metrics

The CLI is a short-lived process, so the metric model is deliberately thin:
the duration of the invocation, the exit code, the mode, and the count of
the operations. A CLI that opens a metrics socket and keeps it open is a
daemon in disguise.

## `doctor` and `bug-report`

`cli doctor` is the operator-facing diagnostic: the binary version and
channel, the install path and any `PATH` shadowing, the authentication
state, the config layer precedence and validity, the terminal capabilities,
the detected shell, the filesystem permissions, the disk space, the update
status and the plugin/MCP health.

`cli bug-report` collects the same facts into a redacted bundle. It never
collects a token, and it says what it collected before it sends anything.
