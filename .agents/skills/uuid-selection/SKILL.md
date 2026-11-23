---
name: uuid-selection
description: "Use when generating identifiers or reviewing code that creates UUIDs. UUIDv7 for database keys and index-critical ids; UUIDv4 for security tokens, session ids and public URLs."
---

# UUID selection

Pick the version by purpose. There is no single default.

## UUIDv7 — stored data and index-critical ids

Use `Uuid::now_v7()` for:

- database primary keys and foreign keys;
- ids that are indexed, sorted, paginated or range-scanned;
- correlation ids and job ids that benefit from time order.

Why:

- v7 is time-ordered, so new rows land near the end of the primary-key B-tree.
  Pages stay dense and range scans stay sequential.
- v4 is random: every insert touches a different page, causing page splits,
  write amplification and cache misses on hot tables.
- The database already defaults to `uuidv7()` (see `db/schema.sql`);
  application-generated keys must match the same ordering guarantee.

## UUIDv4 — opaque and unguessable

Use `Uuid::new_v4()` for:

- security tokens, API keys, password-reset and invite tokens;
- session ids;
- public URLs and share links;
- anything where the creation time must not be inferable.

Why:

- v7 embeds a millisecond timestamp. Anyone holding the id learns when it was
  created and can narrow down neighbouring ids.
- v4 is fully random, so it reveals nothing about when or where it was made.

## Rules

- Default to `Uuid::now_v7()`; switch to `Uuid::new_v4()` only for the
  security and opaque-handle cases above.
- Never use a v7 id as a secret, or as the only unguessable part of a public
  URL.
- Never use a v4 id as a primary key on a hot table.
- When a closure needs a generator, pass the function directly
  (`unwrap_or_else(Uuid::now_v7)`).
- The workspace `uuid` dependency enables both `v4` and `v7`; do not remove
  either feature.
