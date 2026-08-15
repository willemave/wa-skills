---
name: cleanup
description: Review, simplify, and harden recent changes by checking the relevant diff or file scope for reuse, code quality, efficiency, clarity, dead fallbacks, duplicated helpers, stale feature-path leftovers, and low-signal defensive code. Use when Codex needs to review changed code, simplify code, optimize performance, reduce slop, or clean up an iterative patch that feels overbuilt, inconsistent, fallback-heavy, or sloppy before handoff, review, or commit.
---

# Post-Edit Cleanup

Use this skill after implementation is working and the next job is to review the changed code, tighten the patch, simplify code paths, trim unnecessary work, or reduce slop. DO NOT change intended behavior.

## Workflow

1. Determine the smallest clear scope:
   - files or paths explicitly named by the user
   - current staged and/or unstaged git changes
   - files edited earlier in the current turn
   - most recently modified tracked files only when the user asked for review and there is no diff
2. Read the nearest relevant project instructions before judging standards or ownership.
3. Inspect only the relevant diff or touched files.
4. Identify code that exists only because the implementation changed direction during iteration.
5. In `review-only` mode, report findings and stop. Otherwise, simplify only high-confidence issues.
6. Re-run focused validation in `fix-and-validate` mode or when the repository's workflow expects it.
7. Stop when the code is simpler without changing intended behavior.

## Review Roles

For a large enough scope, use read-only sub-agents in parallel. For a tiny diff or one small file, review locally. Sub-agents must inspect only, return concise findings, and never edit files, run `apply_patch`, stage, commit, push, or otherwise mutate the workspace.

Use these review lenses:

- **Reuse:** existing helpers, shared abstractions, duplicate functions, near-duplicate logic, and inline reimplementations.
- **Quality:** redundant state, unnecessary cached or derived values, parameter sprawl, copy-paste variation, leaky ownership, and stringly typed values where typed contracts already exist.
- **Efficiency:** repeated work, duplicate reads/API calls, unnecessary recomputation, avoidable sequential work, hot-path additions, unnecessary pre-checks, broad scans, memory growth, and listener/subscription cleanup.
- **Clarity and standards:** local conventions, module boundaries, weak names, deep nesting, clever code, redundant comments, dead code, and indirection without value.

Aggregate findings before editing. Keep file/symbol, category, problem, recommended fix, and confidence. Discard weak, duplicate, subjective, or instruction-conflicting findings.

## Remove

- Delete dead UI fields that are no longer rendered.
- Delete fallback chains that only support removed behavior.
- Delete one-off helpers that are now called from a single place and can be inlined cleanly.
- Delete compatibility branches that fabricate values no caller needs.
- Delete duplicated transformations when one canonical path is enough.
- Delete comments that explain code that no longer exists or is obvious.
- Delete repeated normalization, tokenization, or query-shaping work when one cached or shared path is enough.
- Replace duplicated code with an existing helper or shared abstraction when the existing helper clearly fits.
- Remove redundant state or stored derived values when callers can compute or receive the value directly.
- Narrow broad reads, scans, or API calls when the changed code only needs a subset.

## Heuristics

- Prefer one obvious path over multiple “just in case” branches.
- Prefer explicit data flow over fallback pyramids.
- Prefer collapsing parallel helper plumbing when the abstraction adds ceremony but not clarity.
- Prefer reusing computed values instead of rebuilding the same intermediate data in loops.
- Prefer a smaller hot path when cleanup also removes repeated work or unnecessary allocations.
- Prefer focused tests over synthetic scaffolding that mirrors the implementation too closely.
- Preserve local patterns when they are intentional or instruction-backed.
- Skip subjective refactors that need product or architecture judgment.
- Keep edits scoped to reviewed files unless a small adjacent change is required to complete the fix correctly.
- Do not churn code just to make it look different.

## Review Pass

Check each touched file for:

- Unused computed properties or helper functions
- Clear typing, parameters and return values
- Fallbacks that hide missing data instead of handling a real case
- Duplicate labels or metadata shown in multiple places
- Temporary feature-flag style branching that is no longer needed
- Parameter lists that can become a single object or dictionary
- Repeated queries, tokenization, parsing, or formatting inside loops
- Test fixtures that are more complicated than the behavior under test
- Duplicate functions or near-duplicate code introduced by the change
- New startup, render, request, worker, or hot-path work without clear need
- String literals where an existing enum, constant, schema, or typed contract already exists
- Over-simplification that collapses separate concerns into one unclear unit

## Validation

- In `fix-and-validate` mode, run the smallest relevant validation for the touched scope.
- Prefer targeted tests, typecheck/compile, and lint/format checks that are real project gates.
- If the change is UI-only and local compiler validation is unavailable, state that plainly.
- If validation is skipped because the user asked not to run it, state that plainly.
- Do not claim cleanup is complete if dead paths still remain in the touched surface.

## Output

Report:

- What was reviewed
- Findings, if `review-only`
- What was removed or collapsed
- What validation ran
- Any remaining cleanup you intentionally left alone because it would widen scope
- If the code is already clean for this rubric, say that directly instead of manufacturing edits.
