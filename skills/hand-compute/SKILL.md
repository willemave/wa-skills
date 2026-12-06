---
name: hand-compute
description: Trace concrete state transitions when debugging races, async ordering, or changes to an existing state machine.
---

# Hand-compute

Use a concrete execution trace when correctness depends on which actor holds which state at a particular time. An unfamiliar file, pure transformation, or obvious stack-trace failure does not by itself need this workflow.

Choose the smallest flow that can expose the disputed invariant. Identify actors, relevant state, events, and ordering. Ground uncertain transitions in actual code or observed responses. Record the state that matters at each consequential transition; do not fill a narrative gap with what the code should do.

For a bug or proposed fix, establish the failing flow before tracing the changed flow. Check adjacent orderings when they could invalidate the correction, such as a retry, overlapping write, stale response, or partial failure. Keep each trace coherent in one place; independent agents may gather context or examine separate complete schedules when available and useful.

For a feature on an existing state machine, trace the proposed user flow and identify missing state, ownership, or transitions. Use those gaps to guide the design. Inspect live inputs only when necessary and authorized; do not require a live trial before every implementation.

For an example of a stale refresh overwriting a save, read [references/stale-refresh.md](references/stale-refresh.md) when needed.

Finish with the failing transition or design gap, the source evidence, and how the correction handles the relevant ordering. A successful trace covers that schedule; state material untested schedules instead of claiming exhaustive proof. Continue through implementation and appropriate runtime validation when the user requested a fix.
