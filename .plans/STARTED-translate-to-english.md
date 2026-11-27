# Translate project content to English

## Goal

All human-readable content in the repository is currently Italian. Translate it to English
without changing behaviour, structure, slide count, or code semantics.

## Scope

In scope (Italian today):

- `README.md`
- `slides/slides.md` (35 slides) and the generated `slides/slides.html`
- `slides/README.md`
- `docs/talk-webapps-rust-dioxus-axum.md`
- `docs/demo-script.md`
- `.devcontainer/README.md`
- Rust user-facing strings: `AppError` messages, validation messages, UI labels
  (`Accedi`, `Esci`, `Titolo`, `Nessun ticket.`, `Caricamento...`, `Vai ai ticket`,
  `Accedi per vedere i ticket.`) and the tests asserting those strings.

Out of scope:

- Rust doc comments (already English).
- Identifiers, file names, routes, CSS class names.
- `AGENTS.md` and `.agents/skills/**` (already English).

## Steps

1. **README.md** — translate prose, tables, code comments and the OIDC flow section.
   Validate: no Italian words left (`grep`), links/paths unchanged.
2. **slides/slides.md** — translate all 35 slides, speaker notes and Marp directives kept
   intact. Rebuild with `make slides`. Validate: 35 `<section>` elements, no Italian left.
3. **slides/README.md** — translate; keep the slide map table and slide count (35) in sync.
4. **docs/talk-webapps-rust-dioxus-axum.md** and **docs/demo-script.md** — translate;
   keep block numbering, timings and commands identical.
5. **.devcontainer/README.md** — translate; keep commands and paths identical.
6. **Rust user-facing strings + tests** — translate `AppError`/validation messages and UI
   labels, update the tests that assert them. Validate: `cargo test --features server`
   and `cargo check -p app --features server` / `--features web --target wasm32-unknown-unknown`.
7. **Final validation** — `make slides`, full `cargo test --features server`, grep for
   residual Italian in docs/slides.

## Notes

- No behaviour change: only strings and prose.
- Each step is committed only after explicit approval.
- Step 6 touches code; drop it if only docs/slides should be translated.
