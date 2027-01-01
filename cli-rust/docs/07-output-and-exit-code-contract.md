# 07 — Output & Exit-Code Contract

The public API of the CLI. **Scripts consume this; it is a contract, not an
implementation detail.**

## The exit-code table

| Code | Meaning |
| --- | --- |
| `0` | success |
| `1` | general / unexpected error |
| `2` | invalid CLI usage, arguments or flags |
| `3` | authentication missing, invalid or expired |
| `4` | authorization / permission denied |
| `5` | resource not found |
| `6` | conflict (version mismatch, duplicate) |
| `7` | input or schema validation error |
| `8` | rate limited |
| `9` | network failure, DNS/TLS error, timeout or offline |
| `10` | server error |
| `11` | client upgrade required |
| `130` | interrupted by SIGINT / Ctrl+C |
| `143` | terminated by SIGTERM |

The table lives in `crates/cli-contracts/src/exit_codes.rs` as a typed enum
with a `code()` and a `from_code()`. The unit test asserts the table is
exactly the documented set — a new code, a renamed code or a shifted number
fails the test.

`130` and `143` are **reserved** for SIGINT and SIGTERM. They are defined
in the contract but not produced by a handler in this slice: the TUI that
would install the handlers is out of scope.

## The envelope

`--json` output is always one versioned envelope:

```json
{ "v": 1, "ok": true,  "data": { "greeting": "Hello, Ada!", "at": 1700000000000 } }
```

```json
{ "v": 1, "ok": false, "error": { "code": "validation_failed", "message": "name must not be empty" } }
```

`requiredPermission` and `correlationId` appear on the error when they
apply, and are omitted otherwise.

## The error-code table

`error.code` is a stable machine-readable string. It is part of the contract
in the same way the exit-code table is: a script branches on it.

| Code | Exit code | Meaning |
| --- | --- | --- |
| `usage` | `2` | invalid CLI usage, arguments or flags |
| `auth_failed` | `3` | authentication missing, invalid or expired |
| `forbidden` | `4` | authorization or permission denied |
| `not_found` | `5` | resource not found |
| `conflict` | `6` | conflict (version mismatch, duplicate) |
| `validation_failed` | `7` | input or schema validation error |
| `rate_limited` | `8` | rate limited |
| `network` | `9` | network failure, timeout or offline |
| `server` | `10` | server error |
| `upgrade_required` | `11` | client upgrade required |
| `internal` | `1` | unclassified error |

The table lives in `crates/cli-contracts/src/envelope.rs` as the `ErrorCode`
enum. Each code maps to exactly one exit code, so **the envelope alone tells
the consumer how the process ended** — a reader never has to hold a second
table in its head. `EnvelopeError::exit_code()` is that mapping, and the
binary takes its exit code from the error instead of hardcoding a number.

One override: a `requiredPermission` present on the error means the failure
was a permission denial, so it exits `4` whatever the code says.

The rules:

- **one envelope version**, `v`, at the top of every machine-readable
  output;
- **data and errors share one shape** — a pipeline reads one stream and
  never has to parse stderr to learn what happened;
- **the error envelope goes to stdout** under `--json`; the human
  diagnostic goes to stderr.

## The stream split

```text
stdout   data only        the result, the JSON, the machine-readable stream
stderr   diagnostics      warnings, progress, the human error message
```

A command that writes a spinner to stdout corrupts the data stream. That
is a contract break, not a style issue.

## `stream-json`

The NDJSON mode — one JSON object per line on stdout, versioned, ordered,
flushed after each line, zero non-JSON chatter — is **documented but not
implemented** in this slice.

## Changing the contract

A change to an exit code, an envelope shape or a flag name is a **breaking
change**. The full procedure is in the `exit-code-contract` skill:

1. bump the envelope version;
2. update the golden fixture;
3. update every consumer in the same change;
4. note the change in the changelog.

The contract test in `crates/cli/tests/cli_contract.rs` is the gate: it
asserts the exit codes 0 / 2 / 7 and the envelope shape, so a drift fails
the build rather than a user's pipeline.
