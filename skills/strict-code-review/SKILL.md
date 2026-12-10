---
name: strict-code-review
description: Run a strict maintainability review of a diff for abstraction quality, file growth, and branching complexity. Use for a deep code quality audit, strict maintainability review, or harsh implementation review.
---

# Strict Code Review

Review a change for implementation quality: abstraction, modularity, legibility, and codebase health. The goal is a change that leaves the code simpler than a first working version would. Working code alone does not pass this review, because structural debt costs every later reader and reviewer.

Apply this standard alongside a behavior and integration review of the full diff. Trace changed paths through their callers and contracts, check failure and edge cases, and assess whether tests cover the changed behavior. A maintainability critique alone is not a complete code review.

## Mode and Scope

Review and audit requests are read-only. Recommend structural alternatives with evidence; implement them only when the user also requests fixes or refactoring. Keep any authorized edits within the requested scope, and distinguish concrete regressions from optional design improvements. Ask the user when a simplification needs a tradeoff decision.

Scale the depth to the diff. A small, local change needs a short read against the list below. A change that adds a module, state, or a new flow needs the full trace.

## What to Look For

The main question is whether a restructuring exists that keeps the behavior and removes whole branches, helpers, modes, or layers ("code judo"). Prefer a change that deletes complexity over one that moves it around. Beyond that, a finding is any of these:

- **File growth.** A PR that pushes a file from under 1,000 lines to over 1,000. Assess cohesion and recommend a split when it would help; accept the growth only for a clear structural reason.
- **Branching growth.** New ad-hoc conditionals, one-off booleans, nullable modes, or special cases added to existing flows, especially in unrelated or already busy functions. Treat this as a design problem. The remedy is usually a typed model, a dispatcher, a state machine, or a dedicated module.
- **Indirection without value.** Thin wrappers, identity abstractions, pass-through helpers, and generic or "magic" mechanisms that hide a simple data shape.
- **Unclear type boundaries.** Unneeded optionality, `any`, `unknown`, or casts; loosely shaped objects where a shared contract could exist; a silent fallback that covers an unclear invariant.
- **Wrong layer.** Feature logic in shared paths, implementation details that leak through an API, a bespoke helper where a canonical one exists, and copy-pasted logic.
- **Brittle orchestration.** Independent work run in sequence for no reason, and related updates that can leave state half-applied. Leave micro-optimizations alone.
- **Refactors that keep the concept count.** Code moved around while the reader still holds the same number of ideas, and "temporary" branches that are likely to stay.

Ground each finding in the current code and account for existing feedback. Give the concrete impact, the simpler alternative with its scope and tradeoffs, and the limits of what you validated.

## Output

Order findings by importance:

1. Correctness and integration failures
2. Structural regressions and missed simplifications
3. Branching complexity, boundary, and type-contract problems
4. File size, decomposition, and modularity
5. Legibility

Prefer a few high-conviction findings to a long list of cosmetic notes.

## Approval Bar

Approve when there is no known correctness or integration regression and no finding above remains without a stated reason. Treat these as blockers unless the author justifies them:

- a plausible restructuring would delete a lot of incidental complexity that the PR keeps
- ad-hoc branching makes an existing flow more tangled
- feature checks are scattered across shared code
- an unnecessary abstraction, wrapper, or cast-heavy contract makes the design more indirect
- the PR duplicates an existing helper, or puts logic in the wrong layer when a canonical home exists

Otherwise leave specific, actionable feedback.
