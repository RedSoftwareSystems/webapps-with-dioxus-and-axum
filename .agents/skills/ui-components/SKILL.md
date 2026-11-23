---
name: ui-components
description: "Use when creating, changing, or reviewing shared/common UI components in `crates/demo-ui`, or when deciding where a UI component belongs. Enforces that `demo-ui` holds presentational components only, with no business logic."
---

# UI Components

Shared/common Dioxus components belong in `crates/demo-ui`.

`demo-ui` must not contain any kind of business logic. It holds presentational components only:

- Props in, events out. Inputs via props; user intent via callbacks/event handlers exposed to the caller.
- No domain models, validation rules, or workflow rules.
- No data fetching, API/database calls, or state stores.
- No routing or route definitions.
- No dependency on other workspace crates except `demo-ui` itself.

Crate-specific views and containers live in their own crates and compose `demo-ui` components.
