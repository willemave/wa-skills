---
name: cleanup
description: Simplify a working patch when the user asks for cleanup or recent edits contain obsolete paths, duplication, or unnecessary complexity.
---

# Post-edit cleanup

Make the requested code simpler without changing intended behavior. Use the smallest clear scope: named files, relevant staged or unstaged changes, or files edited in the current task. Read local guidance where standards or ownership matter.

Inspect the relevant diff and enough surrounding code to establish whether a path or abstraction is needed. Look for obsolete fallbacks, duplicate transformations, unnecessary stored state, pass-through helpers, repeated expensive work, and feature logic in the wrong owner. Reuse an existing helper only when it fits; do not introduce an abstraction just to reduce line count.

In review-only mode, report findings without edits. When cleanup is requested, fix high-confidence issues within scope. Preserve intentional local patterns and unrelated work. Skip subjective refactors that require new product or architecture decisions. Do not manufacture edits if the patch is already clear.

Use independent read-only review agents for a scope large enough to benefit. Give them bounded areas to inspect and aggregate the evidence before editing; review a tiny diff locally.

Run the smallest relevant validation for changed behavior and required project gates. Prefer focused existing checks; do not write tests that only mirror a reversible, low-impact edit. Once relevant checks pass, repeat them only for new changes, failures, or unresolved concerns.

Stop when the touched code is simpler, intended behavior is preserved, and relevant validation is complete or its limitation is stated. Report what was removed or simplified, validation, and any issue left because it would widen scope. Continue any additional handoff or commit work the user requested.
