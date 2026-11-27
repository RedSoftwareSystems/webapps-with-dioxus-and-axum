# Demo script

Sequence to follow on stage. Outline reference: [`talk-webapps-rust-dioxus-axum.md`](./talk-webapps-rust-dioxus-axum.md).

## Pre-flight (30 minutes before)

```bash
docker compose -f docker/compose.yaml up -d db rauthy
export DATABASE_URL=postgres://demo:demo@localhost:5432/demo
export OIDC_ISSUER=https://rauthy.localhost:8443/auth/v1/
export OIDC_CLIENT_ID=demo
export OIDC_REDIRECT_URL=http://localhost:8080/auth/callback
export OIDC_INSECURE_TLS=true
dx serve -p app
```

In the devcontainer the `DATABASE_URL` and `OIDC_*` variables are already set.

- [ ] `http://127.0.0.1:8080` responds
- [ ] login with `user@localhost` / `user` works
- [ ] `/api/me` returns the user after login
- [ ] the form creates a ticket
- [ ] an empty title shows the error
- [ ] browser tab already open, zoom 125%
- [ ] terminal with large font, clean history
- [ ] fallback recording ready

## Block 2 — Axum (7')

**Show** `crates/app/src/main.rs`:

```rust
let router = axum::Router::new()
    .serve_dioxus_application(ServeConfig::new(), App)
    .into_make_service();
```

Then `crates/app/src/server/tickets.rs`, the `#[get]` / `#[post]` part.

**Say**: Axum stays the server. Dioxus mounts on top with a router extension: no second process, no proxy.

**Terminal**:

```bash
curl -s http://127.0.0.1:8080/api/list_tickets
```

## Block 3 — Dioxus (9')

**Show** `crates/app/src/routes.rs`:

1. `enum Route` with `#[layout(Layout)]` and `Outlet`.
2. `use_signal` for the form fields.
3. `use_server_future(list_tickets)` for the initial data.

**Say**: `rsx!` is a macro, not a template. If you get an attribute name wrong, you find out at compile time.

**Live**: type in the form, show that the state is reactive without the network.

## Block 4 — Fullstack (8')

**Show** `crates/app/Cargo.toml`, `[features]` section:

```toml
web = ["dioxus/web"]
server = ["dioxus/server", "dep:axum", "dep:tokio", "dep:sqlx", ...]
```

**Say**: same crate, two binaries. Server-only code sits behind `#[cfg(feature = "server")]`.

**Show** `crates/app/src/server/tickets.rs`:

```rust
#[post("/api/create_ticket")]
pub async fn create_ticket(input: NewTicket) -> ServerFnResult<Ticket> {
    Ok(insert_ticket(input).await?)
}
```

**Say**: the client calls `create_ticket(...)` like a normal function. The macro generates the HTTP stub.

**Strong point**: open DevTools → Network, create a ticket, show the real POST.

## Block 5 — End-to-end demo (6')

1. **Login**: click "Sign in" → Rauthy → `user@localhost` / `user` → back on `/tickets`.
2. **SSR**: disable JavaScript in the browser, reload. The list is still there.
3. **Hydration**: re-enable JS, reload, the form becomes interactive again.
4. **Create**: enter a ticket, show it appear in the list.
5. **Typed error**: submit an empty title from the form → message on the page.
6. **Navigation**: click a ticket, URL changes, no reload.
7. **Hot reload** (if time remains): change a text in `routes.rs`, save, show the update.

Without a session the server function responds `401` with a typed payload:

```bash
curl -s -X POST http://127.0.0.1:8080/api/create_ticket \
  -H 'Content-Type: application/json' \
  -d '{"input":{"title":"","body":""}}'
```

For the validation `422` use the form in the browser (the session is in the cookie).

## Block 6 — OIDC and sessions (4')

**Show** `crates/app/src/main.rs`:

```rust
.route("/auth/login", get(server::auth::login))
.route("/auth/callback", get(server::auth::callback))
.route("/auth/logout", get(server::auth::logout))
```

**Show** `crates/app/src/server/auth.rs`, in particular:

1. `init()`: discovery from `OIDC_ISSUER`.
2. `login()`: state, nonce and PKCE challenge.
3. `callback()`: code exchange, ID token verification, `create_session`.
4. `require_session()`: used by the ticket server functions.

**Show** `crates/app/migrations/0002_auth.sql` (`sessions`, `oidc_login_states`)
and `rauthy/bootstrap/clients.json` (`demo` client, redirect URI).

**Live**: open DevTools → Network, log out/log in and show:

1. `302` from `/auth/login` to Rauthy.
2. Redirect to `/auth/callback?code=...&state=...`.
3. `Set-Cookie: demo_session=...; HttpOnly; SameSite=Lax`.
4. `GET /api/me` returning the user.

**Say**: the OIDC token never reaches the browser; the client only uses the session
cookie. The session lives on Postgres and expires after 8 hours. Without a cookie the
server functions respond `401`.

**Stated limits**: no fine-grained authorization, refresh tokens or federated
logout.

## Key phrases

- "One type, from the database to the DOM."
- "The server is not a detail: it's the same code, compiled twice."
- "The error is not a string: it's data the client can read."
- "OIDC delegates identity; the session stays yours."

## Fallback

If the live demo breaks:

1. Close the terminal, open the recording.
2. Say: "I'll show it recorded, so we don't waste time".
3. Resume from the next slide.

Never debug on stage. Ever.
