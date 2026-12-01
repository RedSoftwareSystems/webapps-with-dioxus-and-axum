# Webapps in Rust with Dioxus and Axum

Talk demo: a fullstack webapp in Rust, with Axum as the server and Dioxus for the UI.

- **SSR + hydration**: the page arrives already rendered by the server, then becomes interactive.
- **Server functions**: one Rust function, two sides. The client calls, the server runs.
- **Postgres** with `sqlx` and embedded migrations.
- **Typed errors**: the client receives structured data, not strings.
- **OIDC login** with Rauthy (test mode) and server-side sessions on Postgres.

## Prerequisites

| Tool | Version used |
|------|--------------|
| Rust | 1.95 |
| Dioxus CLI (`dx`) | 0.7.10 |
| Docker | any recent |
| wasm target | `rustup target add wasm32-unknown-unknown` |

## Running

The devcontainer already starts `db` (Postgres) and `rauthy` (test OIDC IdP).
After changing `.devcontainer/compose.yaml` you need a devcontainer **rebuild/reopen**,
otherwise the new services do not start.

```bash
# Dev server (SSR + hot reload)
dx serve -p app
```

Open <http://localhost:8080>.

- `/` is the page with the logo.
- `/tickets` requires login: use `user@localhost` / `user`.
- Rauthy is at <https://rauthy.localhost:8443> (self-signed certificate: accept the
  browser warning). The OIDC client is called `demo`.
- Rauthy admin UI: <https://rauthy.localhost:8443/auth/v1/admin> with
  `admin@localhost` / `admin` (bootstrap password, development only).

Migrations run at server startup: no manual step.
The `DATABASE_URL` and `OIDC_*` variables are already set by the devcontainer.

### Resetting the Rauthy database

The user and the OIDC client are created on first start, only on an empty Rauthy
database. To reapply `rauthy/bootstrap/*.json`:

```bash
docker compose -f .devcontainer/compose.yaml down -v
```

**Warning:** this removes all devcontainer project volumes (Postgres, Rauthy,
Cargo cache and target), not just Rauthy data.

## Structure

```
crates/
  app/                  # fullstack binary: Axum + Dioxus
    src/main.rs         # entry: serve (server) / launch (web)
    src/routes.rs       # Routable enum only
    src/layout.rs       # header, nav, outlet
    src/pages.rs
    src/pages/          # home, tickets, ticket_detail
    src/auth.rs         # client-visible server fn: current_user
    src/server/         # server only: db, errors, OIDC auth, server functions
      auth.rs           # OIDC discovery, login, callback, sessions
      db.rs             # Postgres pool and migrations
      error.rs          # AppError -> typed response
      tickets.rs        # server functions guarded by the session
    migrations/         # SQL embedded in the binary (tickets + auth)
  shared-types/         # serde DTOs shared by client and server
  demo-ui/              # presentational components, zero logic
rauthy/bootstrap/       # user and OIDC client created on first start
.devcontainer/          # compose with app, db, rauthy
docker/compose.yaml     # alternative stack: Postgres + Rauthy
```

## Commands

```bash
# tests (integration tests use the devcontainer DATABASE_URL)
cargo test --features server

# outside the devcontainer use localhost instead of db
DATABASE_URL=postgres://demo:demo@localhost:5432/demo cargo test --features server

# compile only, no database
cargo check -p app --features server
cargo check -p app --features web --target wasm32-unknown-unknown

# production bundle
dx bundle -p app --platform web
```

## API

| Method | Path | Description |
|--------|------|-------------|
| `GET` | `/auth/login` | redirect to Rauthy (PKCE + state + nonce) |
| `GET` | `/auth/callback` | code exchange, session, cookie |
| `GET` | `/auth/logout` | delete session and cookie |
| `GET` | `/api/me` | current user, or `null` |
| `GET` | `/api/list_tickets` | ticket list (requires session) |
| `POST` | `/api/create_ticket` | create a ticket (requires session) |

## OIDC flow

1. `GET /auth/login` → redirect to Rauthy with `state`, `nonce` and PKCE.
2. Rauthy authenticates the user (`user@localhost` / `user` in test mode).
3. `GET /auth/callback` → code exchange, ID token verification, creation of the
   session on Postgres.
4. The browser receives the `demo_session` cookie (`HttpOnly`, `SameSite=Lax`).
5. Server functions call `require_session`; `/api/me` exposes the current user
   to the UI.

Files involved:

- `crates/app/src/server/auth.rs` — discovery, login, callback, sessions.
- `crates/app/src/auth.rs` — `current_user` server function.
- `crates/app/migrations/0002_auth.sql` — `sessions` and `oidc_login_states` tables.
- `rauthy/bootstrap/clients.json` — `demo` client and redirect URI.

The OIDC token is never sent to the browser: the client only uses the session
cookie. The session expires after 8 hours; the one-time login state after 10 minutes.

Without a session the ticket server functions respond `401` with a typed
payload:

```json
{
  "code": 401,
  "data": {
    "ServerError": {
      "message": "Missing session",
      "code": 401,
      "details": { "code": "unauthorized", "message": "Missing session" }
    }
  }
}
```

Example validation error (empty title) → `422` with
`details.code = "validation"`.

## Notes

- `OIDC_ISSUER` must include the Rauthy issuer path:
  `https://rauthy.localhost:8443/auth/v1/` (Rauthy publishes the issuer with `/auth/v1/`).
- `rauthy.localhost` works both in the browser (`*.localhost` → `127.0.0.1`) and
  in containers (Compose network alias): same issuer for both sides.
- Development only: `LOCAL_TEST=true` uses Rauthy's demo config,
  `OIDC_INSECURE_TLS=true` accepts the self-signed certificate and the session
  cookie has no `Secure`. Production needs real TLS, a `Secure` cookie and
  a non-demo Rauthy config.
- `uuid` has the `js` feature enabled: without it the `wasm32-unknown-unknown` target does not compile.
- Server functions use `#[get("/api/...")]` / `#[post("/api/...")]` with explicit paths. With `#[server]` the path includes a hash of the signature, handy to avoid collisions but awkward to call by hand.
- `sqlx` uses runtime queries, not the `query!` macros: it compiles without a database running. The price is no SQL verification at compile time.
