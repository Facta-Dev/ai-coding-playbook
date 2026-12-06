# 04 — Vertical slicing

How one feature is sliced end to end, and why the slice is the unit of work.

Playbook: `PLAYBOOK_DESKTOP_GPUI.md` §5.4.

## What a slice is

A slice owns one feature end to end:

```text
contracts/   the shared shape it needs
core/        the domain rules it needs
viewmodels/  the state machine and the commands
views/       the rendered surface
services/    the adapters that reach the world
tests/       the cases, per tier
```

Nothing about the feature is scattered across an unrelated layer. A slice
is finished when the user can use it — not when the models exist.

## What a slice is not

A slice is **not** a horizontal layer task. "Write all the models", then
"write all the API calls", then "write all the UI" is not slicing; it is
three phases that each deliver nothing usable.

A slice is also **not** a screen. A screen is one view; a slice is the
whole feature, which may span several views — a list, a detail pane and a
settings section for the same entity.

## The unit of work

The slice is the unit because it is the smallest thing that can be
demonstrated. Each slice:

1. **Names its states.** The slice declares which of the eight `UiStatus`
   values it can be in and the transitions between them. A state the slice
   cannot express is a state the user will see as a blank screen.
2. **Names its threads.** Which hop runs on the UI thread, which on the
   tokio runtime, and where the two meet.
3. **Names its ports.** The view-model declares what it needs; the adapter
   implements it.
4. **Names its gate.** The command that proves it works.

## The order within a slice

The order is part of the design, and it always runs the same way:

```text
1. the contract       the shared shape, versioned
2. the domain rule    the pure rule in core
3. the state machine  the view-model, with the fake port
4. the test           the red test against the fake port
5. the adapter        the real implementation of the port
6. the view           the render, reading the pre-computed state
7. the wiring         the composition root
```

The seam arrives **before** the adapter. A slice that wires the adapter
first has no testable seam and no way to be sure the state machine is
right.

## The worked slice

The template ships a worked example — the `notes` slice — precisely so
every new slice copies a shape rather than inventing one. It shows the
whole sequence: the contract, the domain rule, the view-model with its
fake port, the headless test that reaches every state, the adapter, the
view, and the wiring.

## The rules

- **One slice at a time.** A slice that is half-done is not a slice.
- **The fake comes first.** The fake port and the fake adapter land with
  the view-model, so the state machine is provable before the network is
  involved.
- **The slice ships with its tests.** A slice without a headless
  view-model test covering every state is not done.
- **The slice states its scope.** What is explicitly *not* in this slice is
  written down, because the unstated part is what grows without a review.
- **The smallest slice that delivers a demonstrable capability wins.** A
  slice that needs a new crate, a new port or a new dependency says why
  the existing seam cannot carry it.

## Slicing against the backend

A slice that the backend cannot support yet still ships — against the
port, with the fake. The adapter lands when the endpoint does. This is why
the ports are declared by the consumer: the view-model does not care
whether the real adapter exists yet.

The risk is a slice that only ever runs against the fake. The mitigation is
the contract test: the fake and the real adapter must agree on the shape,
and the contract evals in `evals/` are where that agreement is checked.
