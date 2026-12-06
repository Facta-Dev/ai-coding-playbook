---
name: "demo-cache-policy-check"
description: "Review demo deployment diffs for cache policy correctness; produce a line-anchored report."
division: core
---

# demo Cache Policy Check

A reusable review workflow for cache policy correctness in the demo deployment.

## When to Activate

Activate on any diff that touches public/_headers or a host recipe in demo.

## Core Principles

- Hashed assets are immutable; the entrypoints are revalidated.
- Purging is targeted at the entrypoints, never a wildcard.

## Rules

- No fabricated data; every stat needs a source.
- No code-fenced final output where raw output is expected.

## Research References

| claim                                | source                       | year | link                                  |
| ------------------------------------ | ---------------------------- | ---- | ------------------------------------- |
| the assets are served with a 1y TTL | demo cache policy doc        | 2026 | https://example.invalid/demo/caching  |

## Output Format

Plain text, one finding per line, severity-prefixed, then a summary line.
