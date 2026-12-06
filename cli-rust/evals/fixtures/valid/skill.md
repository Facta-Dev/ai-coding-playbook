---
name: "demo Terminal Sanitizer Author"
description: "Review terminal-output sanitizer patterns in demo crates; produce a line-anchored report on escape-sequence stripping."
division: security
---

# demo Terminal Sanitizer Author

A reusable review workflow for terminal-output sanitizer correctness.

## When to Activate

Activate on any diff that touches crates/demo-*/src/**/*.rs sanitizer code.

## Core Principles

- Untrusted text is sanitized before it reaches the terminal.
- The composition root stays thin.

## Rules

- No fabricated data; every stat needs a source.
- No code-fenced final output where raw output is expected.

## Research References

| claim | source | year | link |
| --- | --- | --- | --- |
| CSI sequences start with ESC [ and end at a final byte | Rust std docs, terminal control sequences | 2024 | https://example.invalid/std/terminal |

## Output Format

Plain text, one finding per line, severity-prefixed, then a summary line.
