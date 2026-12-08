---
name: type-script-helpers
description: Improve TypeScript type models, untyped boundaries, and compiler configuration when the task changes or reviews those contracts.
---

# TypeScript Helpers

Keep types accurate and code direct. Follow the repository's TypeScript version, runtime, module system, validation library, and naming conventions. Reading a TypeScript file alone does not require this workflow.

Inspect compiler settings, package metadata, generated types, and nearby code when they affect the question. Find the authoritative data shape before adding a duplicate interface, assertion, guard, or generic abstraction. Keep a focused task out of unrelated strictness migrations.

- Model mutually exclusive states with discriminated unions when invalid combinations would be a real bug. Check exhaustiveness where every variant needs handling.
- Validate untrusted data at its entry boundary, then pass typed values inward. Reuse existing generated parsers and schemas; do not add duplicate validation without a missing guarantee.
- Prefer inference locally and precise exported contracts. Derive types from authoritative schemas or values when they represent the same concept.
- Use narrowing instead of assertions. Do not use `any`, `as any`, `as unknown as T`, or non-null assertions (`!`); narrow from `unknown` at boundaries. A type guard must establish every fact it claims.
- Brand distinct primitives when confusion would cause a concrete bug, using the existing convention. Use object arguments when they make a call safer or clearer.
- Preserve protocol distinctions among absent, `undefined`, and `null`. Match import and module settings to the actual runtime.
- Prefer ordinary functions and small types. Add advanced generics or overloads only when they encode a useful contract or simplify callers.

For a new project, consider strict compiler settings. Change existing settings only when the task covers that migration. Run relevant project gates for the changed risk; compilation alone cannot establish changed runtime behavior. A read-only explanation does not need tests, and a trivial edit does not justify tests that merely repeat its implementation.

For concrete examples of unions, assertions, schemas, and configuration, read [references/patterns.md](references/patterns.md) only when needed.
