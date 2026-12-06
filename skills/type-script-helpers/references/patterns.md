# TypeScript patterns

Use these patterns when they fit the local version and conventions. They are examples, not requirements to refactor unrelated code.

## Mutually exclusive state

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

## Validated branded value

Branding is useful when two values of the same primitive type must not be mixed. Follow the actual protocol; this example defines an ID as `usr_` followed by lowercase letters or digits.

```ts
declare const userIdBrand: unique symbol;
type UserId = string & { readonly [userIdBrand]: true };

function parseUserId(value: unknown): UserId {
  if (typeof value !== "string" || !/^usr_[a-z0-9]+$/.test(value)) {
    throw new Error("Invalid user id");
  }
  return value as UserId;
}
```

A local assertion records the parser's established invariant. Do not repeat the assertion in callers or claim that a cast performs validation.

## Configuration checking

```ts
type Route = "home" | "settings";
type RouteConfig = { path: string; requiresAuth: boolean };

const routes = {
  home: { path: "/", requiresAuth: false },
  settings: { path: "/settings", requiresAuth: true },
} satisfies Record<Route, RouteConfig>;
```

Use `satisfies` for a compile-time compatibility check while retaining the expression's inferred type. Use `as const` separately when literal values or readonly tuples are intended. Neither validates runtime input.

## Authoritative schemas and boundary behavior

Reuse generated types for protobuf, OpenAPI, GraphQL, or other owned schemas. Use `Pick`, `Omit`, indexed access, or `typeof` when the derived type represents a subset or property of that same contract. A distinct domain concept may deserve its own named type.

Parse external data once where trust changes. Unknown-field handling, versioning, nullability, and parse failures must follow the protocol and compatibility requirements; do not apply a universal ignore-unknown-fields rule.

For module or strictness changes, inspect the runtime, TypeScript version, `module`, `moduleResolution`, and existing lint rules. Adopt `noUncheckedIndexedAccess` or `exactOptionalPropertyTypes` deliberately because they can affect a large existing codebase.
