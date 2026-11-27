# Webapps in Rust with Dioxus and Axum

Talk outline.

| Field | Value |
|-------|-------|
| Title | Webapps in Rust with Dioxus and Axum |
| Duration | 45 minutes (≈40 of content + Q&A) |
| Level | Intermediate — basic Rust assumed, no web experience assumed |
| Format | Slides + live demo, with recorded fallback |
| Reference stack | Dioxus 0.7, Axum 0.8, `sqlx` 0.9, `openidconnect` 4, `tower-http` |

## Goals

By the end the audience should know:

1. How to structure an Axum backend (router, state, errors, middleware).
2. How Dioxus 0.7's UI model works (components, signals, routing).
3. How the two combine into a fullstack app: server functions, SSR, hydration.
4. How to integrate OpenID Connect into a fullstack Rust app: authorization code + PKCE, server-side sessions, protected server functions.
5. What the real costs of the stack are (compile time, WASM, ecosystem).

## Outline

| # | Block | Min | Content |
|---|-------|-----|---------|
| 1 | Why Rust on the web | 4 | The problem: two languages, two models, two bugs. What changes with a single end-to-end stack. What it does *not* solve (compile time, ecosystem, WASM). |
| 2 | Axum: the backend | 7 | `Router`, handlers, extractors, `State`, `tower`/`tower-http` middleware, typed errors. Live: 3 endpoints + `/health`. |
| 3 | Dioxus 0.7: the UI | 9 | `rsx!`, components, props, `Signal`/`use_signal`, `use_memo`, `use_resource`, `Routable`. Live: list + reactive form. |
| 4 | Fullstack: joining the two | 8 | Workspace structure, `server`/`web` features, `#[server]`/`#[post]`, hydration and `use_server_future`, the client/server boundary. How Axum stays the server (extended/merged router). |
| 5 | End-to-end demo | 6 | Full flow: OIDC login → form → server fn → DB (`sqlx`) → SSR render → hydration → client-side navigation. |
| 6 | OIDC and sessions | 4 | Authorization code + PKCE, state/nonce, callback, ID token, session on Postgres, cookie, protected server functions. |
| 7 | Beyond the demo | 2 | Errors, testing, `dx bundle`, WASM size, single-binary deploy. |
| 8 | Q&A | 2–5 | Buffer. |

Total content: ~40 min + Q&A.

## Block details

### 1. Intro — Why Rust on the web (4')

- Why a talk: the typical webapp has 2 codebases, 2 sets of types, 2 ways to be wrong.
- Thesis: fullstack Rust = one shared type from the DB to the DOM.
- Honesty: compile time (cold build minutes, incremental loop ~1 s on a small app), younger UI ecosystem, WASM ~700 KB gz vs ~250 KB Angular (no per-route code splitting).
- Talk map (1 slide).

### 2. Axum — the backend (7')

- `Router` + `get`/`post`, path params, `Json<T>`.
- `State` and `AppState` (DB pool, config).
- Errors: custom `IntoResponse` + `thiserror` → consistent JSON responses.
- Middleware: `TraceLayer`, `CorsLayer`, timeout.
- Demo: `GET /api/health`, `GET /api/items`, `POST /api/items`.
- Slide "why Axum": tower ecosystem, zero-magic, composable.

### 3. Dioxus 0.7 — the UI (9')

- `rsx!` as a macro, not a template language: it's Rust, so type-checked.
- Components = `#[component]` functions, owned props + `PartialEq`.
- Fine-grained reactivity: `Signal`, `.read()`/`.write()`, `use_memo`, `use_resource`.
- Routing: `Routable` enum, `#[layout]`, `Outlet`.
- Demo: counter → list → form with client validation.
- Slide: "what it is NOT" (not React with Rust on top; no global VDOM diff).

### 4. Fullstack — joining the two (8')

- Workspace structure: `crates/app` (fullstack binary), `crates/shared-types` (DTOs), `crates/demo-ui` (presentational components).
- Inside `app`: `routes.rs` and `pages/` are shared; `server/` is server-only, behind `#[cfg(feature = "server")]`.
- Split into two binaries via feature flags: `server` vs `web`.
- `#[server]` / `#[post]`: same signature, generated endpoint, typed client stub.
- Hydration: HTML from the server, then the client takes over. Golden rule: identical first render.
- `use_server_future` vs `use_resource` (data already present at first paint).
- Browser-only code only in `use_effect`.
- How they coexist: Axum as the real server, Dioxus mounted on top; public APIs and server fns in the same router.
- Slide: SSR request → hydrate → server fn diagram.

### 5. End-to-end demo (6')

Minimal but complete app (e.g. "ticket/note"):

1. `dx serve` → SSR visible with JS disabled.
2. OIDC login → Rauthy → callback → session.
3. Form → server fn → `sqlx` → insert.
4. Client-side navigation without reload.
5. A server-side validation error that reaches the client typed.
6. (If time) hot reload: change the UI, see it immediately.

### 6. OIDC and sessions (4')

- Why OIDC: identity is delegated to an external provider, the demo does not handle passwords.
- Authorization code + PKCE flow: `/auth/login` generates state, nonce and code challenge; Rauthy authenticates; `/auth/callback` exchanges the code and verifies the ID token.
- Discovery from `OIDC_ISSUER`; `demo` client configured in `rauthy/bootstrap/clients.json`.
- Server-side session on Postgres (`sessions`), `HttpOnly` + `SameSite=Lax` cookie; `oidc_login_states` keeps the nonce and PKCE verifier only once.
- Server functions call `require_session`; the UI uses `current_user` (`/api/me`). Without a session: `401` with a typed error.
- Stated boundary: no fine-grained authorization, refresh tokens or federated logout. Rauthy in test mode is demo infrastructure.

### 7. Beyond the demo (2')

- IDs: UUIDv7 for DB keys, v4 for tokens/public URLs.
- Testing: unit tests on handlers, component tests, e2e.
- Build: `dx bundle`, `wasm-opt`, release profile, embedded assets → one binary.
- Deploy: Docker / fly.io / VPS, a single artifact.
- **Out of scope, stated**: fine-grained authorization, real deployment, CI, observability, browser e2e tests.

## Things to prepare beforehand

- **Demo repo**: scaffolding done (workspace: `crates/app`, `crates/shared-types`, `crates/demo-ui`). OIDC implemented in `crates/app/src/server/auth.rs`; Rauthy in test mode creates `user@localhost` / `user` and the `demo` OIDC client.
- **Fallback**: demo recording + tagged `demo-final` branch, if the live fails.
- **"Comparisons" slide**: Leptos/Yew one line each, no flame.
- **API check**: verify in the 0.7 docs the exact API to extend Dioxus's Axum router before putting it on a slide.
- **Auth questions**: ready answer on the implemented flow (PKCE, state/nonce, DB session) and on the stated limits (fine-grained authorization, refresh tokens, federated logout).

## Status

- [x] Outline approved
- [x] OIDC implemented and documented
- [x] Demo project scaffolding
- [x] Slides
- [ ] Fallback recording
