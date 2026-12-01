# Template: `tasks.json`

> The machine-readable build order for a blueprint bundle. A dependency graph,
> not a checklist: it lets independent branches run in parallel and lets an
> interrupted build resume without a human. Bundle mode only; single-file mode
> has no task manifest and resumes manually.
>
> Contract: `PLAYBOOK_BLUEPRINT.md` in the playbook repository.

`tasks.json` sits at the bundle root beside `blueprint.md`. `blueprint.md`
explains *why*, `epics/*.md` explain *how*, and `tasks.json` answers *what
next* after a context reset.

## Shape

A JSON array of task objects. No wrapper, no metadata envelope.

```json
[ { "id": "E1-T1", "...": "..." }, { "id": "E1-T2", "...": "..." } ]
```

## Fields

| Field | Type | Rules |
|---|---|---|
| `id` | string | `E{epic}-T{n}`, unique, never renumbered after emission. |
| `title` | string | Imperative, ≤ 60 characters. |
| `epic` | string | Slug of the emitted epic file, without extension. |
| `dependencies` | string[] | Task ids that must be `done` first; `[]` for roots. Real ordering constraints, not narrative order. |
| `priority` | string | `p0` blocks a usable build · `p1` needed for launch · `p2` deferrable. Metadata only; it never selects the next task. |
| `acceptance` | string[] | 2–6 EARS criteria: `WHEN <trigger> THE SYSTEM SHALL <observable response>`. At least one failure or edge case. Every string stands alone; a reader never needs `blueprint.md` to understand it. |
| `verify` | string[] | **Always an array**, even with one command. Every command runs from the target project root and exits 0 when the task is correct. Wrap documented error paths: `status=0; cmd \|\| status=$?; test "$status" -eq N`. |
| `checkpoint` | string | `step-{NN}-{slug}`, the same tag the matching §9 step carries. The rollback target. |
| `files` | string[] | Paths this task creates or edits; ≤ 5. Glob patterns allowed. Two ready tasks may run concurrently only if their arrays do not intersect. |
| `status` | string | `pending` · `in_progress` · `done`. Every task starts `pending`. |

## Rules that decide whether the bundle runs

- **Path closure.** Every path a `verify` command names — test file, config,
  fixture — is authored by this task's `files`, an earlier task's `files`, or a
  file under `workspace/`. A path in none of the three is a gate that runs a
  file nothing creates.
- **Exit-code truth.** A line whose success case is a non-zero exit (documented
  error code, expected `grep` miss, expected 404) must be wrapped so the line
  itself exits 0. A bare `!` or `test $? -ne 0` is not a gate.
- **Array order is the build order.** Sort once at emission; never re-rank at
  runtime. `priority` is for humans and for the scope-cut conversation.
- **Split when oversized.** More than 6 acceptance criteria or more than 5
  files means two tasks. Oversized tasks are the most common cause of a stalled
  autonomous build.
- **No external party is a task.** Store review, a human sign-off, a real
  device, DNS propagation: post-build launch checklist, not a gate.
- **No task breaks an earlier task's `verify`.** A requirement ships in the
  step whose code satisfies it, never earlier (env validation is the canonical
  example).

## Resume protocol

1. Read `tasks.json` fresh from disk — never a remembered copy.
2. **Crash recovery first.** For every task at `status: in_progress`, run its
   full `verify` array from the target project root. All exit 0 → set `done`.
   Any failure → finish that task, re-verify, then set `done`. Never reset it
   to `pending` and never start anything else until it resolves. More than one
   `in_progress` is legal only while parallel agents are genuinely running.
3. **Ready set** = `pending` tasks whose dependencies are all `done`.
4. Pick the first ready task **in array order**.
5. Set `in_progress` and write the file **before** touching code.
6. Execute only that task from its epic file; the epic is self-contained.
7. Run every command in `verify`, in order, from the target project root. The
   task is done only when the last one exits 0. A failing verify is never a
   reason to edit the command.
8. Set `done`, write the file, commit and tag the checkpoint. One commit and
   one tag per task.
9. Return to step 3.
