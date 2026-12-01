---
marp: true
theme: default
paginate: true
size: 16:9
header: 'Webapps in Rust with Dioxus and Axum'
style: |
  @import url('https://fonts.googleapis.com/css2?family=DM+Sans:ital,opsz,wght@0,9..40,400;0,9..40,500;0,9..40,600;0,9..40,700;1,9..40,400&family=Instrument+Serif:ital@0;1&display=swap');

  :root {
    --bg: #080d09;
    --bg-elev: #0f1711;
    --bg-card: #16221a;
    --line: #2c3d31;
    --line-strong: #435a4a;
    --text: #f7f4ea;
    --text-muted: #d8d3c6;
    --text-dim: #b0ab9e;
    --verde: #008c45;
    --verde-bright: #3fbf72;
    --oro: #d4af37;
    --rosso: #cd212a;
    --rosso-bright: #f06a6a;
    --avorio: #f4f5f0;
  }

  section {
    background-color: var(--bg);
    background-image: linear-gradient(90deg,
        var(--verde) 0 33.33%,
        var(--avorio) 33.33% 66.66%,
        var(--rosso) 66.66% 100%);
    background-repeat: no-repeat;
    background-position: bottom;
    background-size: 100% 4px;
    color: var(--text);
    color-scheme: dark;
    font-family: "DM Sans", system-ui, -apple-system, sans-serif;
    font-size: 27px;
  }

  section::before {
    content: "";
    position: absolute;
    top: 20px;
    right: 28px;
    width: 92px;
    height: 51px;
    background: var(--avorio) url("https://red.software.systems/media/logo_red_acc759211f.svg") no-repeat center / 76px auto;
    border-radius: 8px;
    box-shadow: 0 2px 10px rgba(0, 0, 0, 0.35);
    z-index: 1;
  }

  section.lead {
    text-align: center;
  }

  h1, h2 {
    color: var(--text);
    font-family: "Instrument Serif", Georgia, "Times New Roman", serif;
    font-weight: 400;
  }

  h1 em, h2 em {
    color: var(--rosso-bright);
    font-style: italic;
  }

  strong {
    color: var(--avorio);
  }

  a {
    color: var(--rosso-bright);
  }

  code {
    font-size: 0.82em;
    background: var(--bg-card);
    color: var(--avorio);
    border: 1px solid var(--line);
    border-radius: 4px;
    padding: 0.1em 0.3em;
  }

  pre {
    background: var(--bg-elev);
    border: 1px solid var(--line);
    border-radius: 8px;
  }

  pre code {
    background: transparent;
    border: 0;
    padding: 0;
  }

  table {
    font-size: 0.78em;
  }

  th {
    background: var(--bg-card);
    color: var(--avorio);
  }

  td, th {
    border-color: var(--line);
  }

  blockquote {
    border-left: 4px solid var(--rosso);
    padding-left: 1rem;
    font-style: normal;
    color: var(--text-muted);
  }

  header, footer {
    color: var(--text-dim);
  }

  section::after {
    color: var(--text-dim);
  }
---

<!-- _class: lead -->
<!-- _paginate: false -->
<!-- _header: '' -->

# Webapps in Rust

## with Dioxus and Axum

One type, from the database to the DOM.

<!--
Duration: 45 minutes.
Rule: never debug on stage. If something breaks, the recording plays.
-->

---

# What we'll cover

1. Why Rust on the web
2. Axum: the backend
3. Dioxus 0.7: the UI
4. Fullstack: joining the two
5. End-to-end demo
6. OIDC and sessions
7. Beyond the demo

---

<!-- _class: lead -->

# 1 · Why Rust on the web

<!-- 4 minutes -->

---

# The typical webapp

```
  TypeScript  ──►  JSON  ──►  Rust
      │                        │
   UI types                DB types
      │                        │
      └──── two models ────────┘
```

- Two codebases, two sets of types, two ways to be wrong.
- The contract between them is... a convention.
- You find the type bug in production.

---

# What changes

```rust
// shared-types/src/lib.rs
#[derive(Serialize, Deserialize)]
pub struct Ticket {
    pub id: Uuid,
    pub title: String,
    pub done: bool,
}
```

- The same type compiles on the server **and** in the browser.
- Change a field: the compiler lists every place to fix.
- No codegen, no schema to keep in sync.

---

# What it does *not* solve

| Cost | Reality |
|------|---------|
| Compile time | Cold: minutes (tsc: seconds). Incremental loop: ~1 s, RSX hot reload sub-second |
| UI ecosystem | Younger than React |
| WASM | ~700 KB gz vs ~250 KB Angular; no per-route code splitting |
| Assumptions | Fewer Rust devs than TS devs |

---

<!-- _class: lead -->

# 2 · Axum: the backend

<!-- 7 minutes -->

---

# Axum in three concepts

```rust
let app = Router::new()
    .route("/api/health", get(health))
    .route("/api/tickets", get(list).post(create))
    .with_state(state);

axum::serve(listener, app).await?;
```

- **Router**: composition, not configuration.
- **Handler**: an async function, no trait to implement.
- **Extractor**: parameters come from the signature types.

---

# Handlers and extractors

```rust
async fn create(
    State(pool): State<PgPool>,
    Json(input): Json<NewTicket>,
) -> Result<Json<Ticket>, AppError> {
    let ticket = insert(&pool, input).await?;
    Ok(Json(ticket))
}
```

- `State` → pool, config, anything.
- `Json<T>` → deserialized body, or automatic `400`.
- The return type *is* the response.

---

# Errors: the type decides the status

```rust
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        (self.status(), Json(self.api_error())).into_response()
    }
}
```

| Variant | Status | Payload |
|---------|--------|---------|
| `Validation` | 422 | user-facing message |
| `NotFound` | 404 | user-facing message |
| `Database` | 500 | `"Internal error"` |

> Internal details never leave the server.

---

# Why Axum

- Built on `tower`: composable middleware, not a framework of its own.
- Zero magic: what you read is what runs.
- It is the server Dioxus uses under the hood.

> You don't have to choose between Axum and Dioxus: they are the same stack.

---

<!-- _class: lead -->

# 3 · Dioxus 0.7: the UI

<!-- 9 minutes -->

---

# `rsx!` is a macro

```rust
rsx! {
    main { class: "container",
        h1 { "Tickets" }
        for ticket in tickets {
            p { key: "{ticket.id}", "{ticket.title}" }
        }
    }
}
```

- It's not a template language: it's Rust.
- Wrong attribute? Compile error.
- `if`, `for`, `match` are the real ones.

---

# Components and state

```rust
#[component]
fn Counter() -> Element {
    let mut count = use_signal(|| 0);

    rsx! {
        button {
            onclick: move |_| count += 1,
            "Click: {count}"
        }
    }
}
```

- Component = function with `#[component]`.
- `Signal`: reads and writes, and whoever reads re-renders.
- No `setState`, no dependencies to declare.

---

# Typed routing

```rust
#[derive(Routable, Clone, PartialEq)]
enum Route {
    #[layout(Layout)]
    #[route("/")]
    Home {},
    #[route("/tickets/:id")]
    TicketDetail { id: String },
}
```

- Routes are an `enum`: the compiler knows which ones exist.
- `Link { to: Route::Home {} }` cannot point to a nonexistent page.
- `Outlet` for shared layouts.

---

# What Dioxus *is not*

- It's not "React with Rust on top": no global VDOM diff.
- It's not a web-only framework: same code for desktop and mobile.
- It's not magic: if the first server and client render diverge, hydration breaks.

> Golden rule: the first render must be identical.

---

<!-- _class: lead -->

# 4 · Fullstack: joining the two

<!-- 8 minutes -->

---

# One crate, two binaries

```toml
[features]
web    = ["dioxus/web"]
server = ["dioxus/server", "dep:axum", "dep:tokio", "dep:sqlx"]
```

- `dx serve` compiles **both**.
- Server-only code sits behind `#[cfg(feature = "server")]`.
- `sqlx` never enters the WASM bundle.

---

# Workspace structure

```
crates/
  app/                  # fullstack binary
    src/main.rs         # Axum + Dioxus
    src/routes.rs       # Route enum
    src/pages/          # shared UI
    src/auth.rs         # current_user (client-visible)
    src/server/         # server only: db, errors, OIDC auth
    migrations/         # embedded SQL
  shared-types/         # serde DTOs
  demo-ui/              # presentational components
rauthy/bootstrap/       # OIDC user + client
```

- `app` compiles twice: `web` and `server`.
- `shared-types` is the only contract between the two sides.
- `server/` never enters the WASM bundle.

---

# Axum stays the server

```rust
let router = axum::Router::new()
    .serve_dioxus_application(ServeConfig::new(), App)
    .into_make_service();
```

- One process, one origin, one deploy.
- Your Axum routes and the server functions coexist.
- No proxy, no CORS.

---

# Server functions

```rust
#[post("/api/create_ticket")]
pub async fn create_ticket(input: NewTicket) -> ServerFnResult<Ticket> {
    Ok(insert_ticket(input).await?)
}
```

On the client:

```rust
let ticket = create_ticket(input).await?;
```

- Same signature, two implementations generated by the macro.
- The client makes a real POST: look at it in DevTools.

<!--
In the demo the function also takes `cookies: CookieJar` and calls
`require_session` before the DB. The client signature doesn't change: it only passes `input`.
Auth detail: block 6.
-->

---

# SSR → hydration

```
  GET /tickets              ┌──────────────┐
  ────────────────────────► │  Axum + SSR  │
                            └──────┬───────┘
                                   │ HTML already rendered
                                   ▼
                            ┌──────────────┐
                            │   Browser    │
                            └──────┬───────┘
                                   │ wasm + events
                                   ▼
                            ┌──────────────┐
                            │  interactive │
                            └──────────────┘
```

- With JS disabled the page **is already there** (active session).
- `use_server_future` puts the data in the initial HTML.

---

<!-- _class: lead -->

# 5 · End-to-end demo

<!-- 6 minutes -->

---

# What to watch

1. **Home**: SSR of the page with the logo.
2. **Login**: `/auth/login` → Rauthy (`user@localhost` / `user`) → callback → cookie.
3. **SSR**: JS off, `/tickets` already has the list.
4. **Hydration**: JS on, the form comes alive.
5. **Create**: form → server fn → Postgres → list.
6. **Error**: empty title → message on the page.
7. **Navigation**: client-side, no reload.
8. **Session**: `/api/me` and `401` without a cookie.

---

# The error is data

```json
{
  "code": 422,
  "data": {
    "ServerError": {
      "message": "Title is required",
      "code": 422,
      "details": {
        "code": "validation",
        "message": "Title is required"
      }
    }
  }
}
```

- `details` carries the typed payload.
- The client decodes into `ApiError`, not a string.

---

<!-- _class: lead -->

# 6 · OIDC and sessions

<!-- 4 minutes -->

---

# Authorization code + PKCE

```
Browser              Axum                     Rauthy
   │  GET /auth/login  │                        │
   │──────────────────►│ state + nonce + PKCE   │
   │                   │───────────────────────►│
   │                   │                        │ login
   │  GET /auth/callback?code=...&state=...     │
   │──────────────────►│                        │
   │                   │── code + verifier ────►│
   │                   │◄── id_token ───────────│
   │◄── session cookie ─                        │
```

- `state` and `nonce` stored in `oidc_login_states`, single-use.
- The ID token is verified before creating the session.
- No passwords in the demo database.

---

# Login and callback

```rust
// main.rs
.route("/auth/login", get(server::auth::login))
.route("/auth/callback", get(server::auth::callback))
.route("/auth/logout", get(server::auth::logout))
```

```rust
// server/auth.rs — callback
let claims = id_token.claims(&verifier, &Nonce::new(nonce))?;
let session_id = create_session(pool, email, name).await?;
let cookie = Cookie::build((SESSION_COOKIE, session_id.to_string()))
    .http_only(true)
    .same_site(SameSite::Lax)
    .build();
```

- Session on Postgres, not in the token.
- `HttpOnly` + `SameSite=Lax` cookie.

---

# Session and server function

```rust
// server/tickets.rs
#[get("/api/list_tickets", cookies: CookieJar)]
pub async fn list_tickets() -> ServerFnResult<Vec<Ticket>> {
    require_session(&cookies).await?;
    Ok(fetch_tickets().await?)
}
```

```rust
// auth.rs — client-visible
#[get("/api/me", cookies: CookieJar)]
pub async fn current_user() -> ServerFnResult<Option<AuthUser>> { ... }
```

- The client never sees the OIDC token: only the session cookie.
- Without a session: `401` with a typed payload.
- Out of scope: fine-grained authorization, refresh tokens, federated logout.

---

<!-- _class: lead -->

# 7 · Beyond the demo

<!-- 2 minutes -->

---

# Real numbers

| Artifact | Debug | Release |
|----------|-------|---------|
| Client (`public/`) | 53 MB | **2.5 MB** |
| WASM | — | **2.5 MB** |
| Server binary | 154 MB | **17 MB** |

- `dx bundle` does minification, compression, hashing.
- One artifact to deploy: the binary.

---

# Three real traps

1. `uuid` on `wasm32-unknown-unknown` needs the `js` feature.
2. `#[server]` adds a hash to the path: use `#[get("/api/...")]` for clean paths.
3. `dioxus_ssr::render_element` wants a runtime: in tests use `VirtualDom::new`.

---

# Out of scope, stated

- **Fine-grained authorization**: roles and permissions deserve their own talk.
- Refresh tokens and federated logout.
- Real deployment, CI, observability.
- Browser e2e tests.

---

# Takeaways

1. One shared type is worth ten conventions.
2. Axum and Dioxus don't compete: they compose.
3. Server functions are just functions, until you look at the network.
4. OIDC: delegated identity, your own session.
5. Typed errors change the user experience.

---

<!-- _class: lead -->
<!-- _paginate: false -->
<!-- _header: '' -->

# Questions?

Demo repo and slides:

```
github.com/RedSoftwareSystems/webapps-with-dioxus-and-axum
```

**Dioxus** · [dioxuslabs.com](https://dioxuslabs.com) · [GitHub](https://github.com/DioxusLabs/dioxus) · [Discord](https://discord.gg/XgGxMSkvUM)

**Axum** · [docs.rs/axum](https://docs.rs/axum) · [GitHub](https://github.com/tokio-rs/axum) · [Discord](https://discord.gg/tokio)

> Axum lives in the Tokio Discord: `#axum`.
