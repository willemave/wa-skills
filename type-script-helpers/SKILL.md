---
name: type-script-helpers
description: Apply TypeScript type-system discipline and practical best practices when writing, editing, debugging, or reviewing .ts and .tsx files, public APIs, runtime boundaries, tsconfig settings, or type-aware lint rules. Use for safer data modeling, narrowing, schema-derived types, strictness migrations, and removing unsafe any, assertions, or casts.
---

# TypeScript Helpers

Use the type checker to rule out bugs while keeping code direct and readable. Match the repository's TypeScript version, runtime, module system, validation library, and local conventions before introducing a new pattern.

## Work in this order

- Inspect `tsconfig.json`, `package.json`, nearby code, generated types, and lint/test commands.
- Identify the authoritative data shape and every untyped boundary.
- Improve the model before adding guards, assertions, overloads, or complex generics.
- Make the smallest coherent change; do not turn a focused task into a strictness migration.
- Run the narrowest relevant type-check, lint, and tests. Never claim safety from compilation alone when behavior changed.

## Prefer these defaults

- Enable `strict`. For new codebases, also prefer `noUncheckedIndexedAccess` and `exactOptionalPropertyTypes`; adopt them deliberately in existing projects because they can expose broad cleanup.
- Treat external input as `unknown`: JSON, API responses, storage, environment variables, messages, database results, and caught errors. Parse or validate it once at the boundary, then pass typed values inward.
- Model mutually exclusive states with discriminated unions, not booleans plus optional-field bags.
- Make switches over unions exhaustive with `never`.
- Give semantically different primitives distinct types when mixing them would be a real bug. Brand at a validated constructor or parser, and keep the assertion inside that small boundary.
- Derive types from authoritative schemas and existing values. Prefer generated types, `typeof`, indexed access, `Pick`, `Omit`, `Parameters`, `ReturnType`, and `Awaited` over duplicated interfaces.
- Prefer inference for local implementation details; annotate exported APIs, recursion, overload boundaries, and places where the annotation prevents accidental widening.
- Use `satisfies` when checking an object while preserving its specific inferred type. Use `as const` only when literal values or readonly tuples are intended.
- Narrow with discriminants, equality, `in`, `typeof`, or `instanceof` before writing a custom type guard. A type guard must validate every fact it claims.
- Avoid `any`, unchecked `as`, non-null assertions (`!`), and definite-assignment assertions. If one is unavoidable, isolate it, explain the invariant, and test the boundary. Prefer a precise local cast to weakening a public type.
- Distinguish absence from `undefined` and `null`; follow the external protocol instead of using them interchangeably.
- Use `import type` and `export type` for type-only dependencies. Match `module` and `moduleResolution` to the actual runtime or bundler; TypeScript must model how the emitted import resolves.
- Prefer small, composable types and ordinary functions. Do not add advanced conditional types, overloads, enums, namespaces, or generic abstractions unless they materially simplify the caller or encode a real invariant.
- Use type-aware `typescript-eslint` rules where the project supports them. Prioritize unsafe operations, unhandled promises, unnecessary assertions, and explicit `any`; do not add noisy style rules without a concrete payoff.
- Keep runtime tests for parsing, error paths, and business behavior. Types do not validate data or replace tests.

## Examples

Model only valid states and make handling exhaustive:

```ts
type LoadState<T> =
  | { kind: "idle" }
  | { kind: "loading" }
  | { kind: "ready"; value: T }
  | { kind: "failed"; error: Error };

function label<T>(state: LoadState<T>): string {
  switch (state.kind) {
    case "idle": return "Idle";
    case "loading": return "Loading";
    case "ready": return "Ready";
    case "failed": return state.error.message;
    default: {
      const exhaustive: never = state;
      return exhaustive;
    }
  }
}
```

Validate and brand at an untyped boundary:

```ts
declare const userIdBrand: unique symbol;
type UserId = string & { readonly [userIdBrand]: true };

function parseUserId(value: unknown): UserId {
  if (typeof value !== "string" || !/^[0-9a-f-]{36}$/i.test(value)) {
    throw new Error("Invalid user id");
  }
  return value as UserId; // Local proof boundary; do not repeat downstream.
}
```

Validate configuration without widening literals:

```ts
type Route = "home" | "settings";
type RouteConfig = { path: string; requiresAuth: boolean };

const routes = {
  home: { path: "/", requiresAuth: false },
  settings: { path: "/settings", requiresAuth: true },
} satisfies Record<Route, RouteConfig>;
```

## Review checklist

- Can invalid combinations still be constructed?
- Can boundary data enter without validation?
- Does an assertion claim more than runtime evidence proves?
- Will adding a union member produce a compiler error at every handler?
- Is a hand-written type duplicating a schema or implementation value?
- Do optional properties accurately distinguish missing from present-with-`undefined`?
- Do compiler, lint, and tests cover the changed seam?
