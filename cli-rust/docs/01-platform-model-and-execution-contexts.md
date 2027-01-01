# 01 — Platform Model & Execution Contexts

A CLI runs in one of two materially different contexts. Most bugs in this
family come from code that assumes the wrong one.

## The two contexts

| | **Pipe** (not a TTY) | **Terminal** (a TTY) |
| --- | --- | --- |
| stdout | data, parsed by a program | rendered for a human |
| stderr | diagnostics, often discarded | progress, warnings, prompts |
| prompting | **never** — it hangs the pipeline | allowed |
| colour | off (`NO_COLOR`, `CI`, `TERM=dumb`) | on, if the terminal supports it |
| output shape | `--json` (machine-readable) | aligned tables, human text |

The mode router decides: `crates/cli/src/app/mod.rs::select_mode()`.

```text
--serve                -> ServeRpc
a subcommand           -> Subcommand
--print, or !is_tty    -> PrintHeadless
otherwise              -> InteractiveTui
```

`select_mode` takes `is_tty` as an argument, so the decision is a pure
function and a test never needs a real terminal.

## The rules that follow

- **Never prompt when stdout is not a TTY.** The check is the *output*
  stream, not the input stream: `cmd | less` is still a human watching, and
  `cmd < /dev/null > out.txt` is not.
- **stdout carries data only.** A spinner, a progress bar or a coloured
  table written to stdout corrupts the machine-readable stream.
- **The human and machine formats are the same data.** The `--json` envelope
  and the human table are two renderings of one result, never two
  computations.
- **Errors are data too.** On `--json`, the error envelope goes to **stdout**
  and the human diagnostic to stderr. A pipeline reads one stream; a script
  never has to parse stderr to learn what happened.
- **`NO_COLOR`, `TERM=dumb` and `CI` are honoured.** A missing colour
  capability is a degraded rendering, never a failure.

## The trust boundary

The process is the trust boundary. Everything the CLI reads — a config file,
an env var, a server response, a filename — is untrusted input until it has
been parsed and validated. See
[Security & the Sanitizer](10-security-and-sanitizer.md).

## The OS matrix

Linux, macOS and Windows differ in paths, shells, signals and the
ability to overwrite a running binary. The differences live in one file,
`crates/cli/src/adapters/paths.rs`, behind `cfg(target_os)`. Nothing else in
the crate branches on the OS.
