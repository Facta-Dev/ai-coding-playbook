---
name: "demo Terminal Sanitizer Author"
description: "Review terminal-output sanitizer patterns in demo crates; produce a line-anchored report."
---

# demo Terminal Sanitizer Author

## When to Activate

Activate on any diff that touches crates/demo-*/src/**/*.rs sanitizer code.

## Core Principles

- Untrusted text is sanitized before it reaches the terminal.

## Rules

- No fabricated data; every stat needs a source.

## Research References

| claim | source | year | link |
| --- | --- | --- | --- |

## Output Format

Plain text, one finding per line.
