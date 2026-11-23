# Demo script

Sequenza da seguire a palco. Riferimento scaletta: [`talk-webapps-rust-dioxus-axum.md`](./talk-webapps-rust-dioxus-axum.md).

## Pre-flight (30 minuti prima)

```bash
docker compose -f docker/compose.yaml up -d db rauthy
export DATABASE_URL=postgres://demo:demo@localhost:5432/demo
export OIDC_ISSUER=https://rauthy.localhost:8443/auth/v1/
export OIDC_CLIENT_ID=demo
export OIDC_REDIRECT_URL=http://localhost:8080/auth/callback
export OIDC_INSECURE_TLS=true
dx serve -p app
```

Nel devcontainer le variabili `DATABASE_URL` e `OIDC_*` sono già impostate.

- [ ] `http://127.0.0.1:8080` risponde
- [ ] login con `user@localhost` / `user` funziona
- [ ] `/api/me` restituisce l'utente dopo il login
- [ ] il form crea un ticket
- [ ] un titolo vuoto mostra l'errore
- [ ] tab del browser già aperta, zoom 125%
- [ ] terminale con font grande, history pulita
- [ ] registrazione di fallback pronta

## Blocco 2 — Axum (7')

**Mostrare** `crates/app/src/main.rs`:

```rust
let router = axum::Router::new()
    .serve_dioxus_application(ServeConfig::new(), App)
    .into_make_service();
```

Poi `crates/app/src/server/tickets.rs`, la parte `#[get]` / `#[post]`.

**Da dire**: Axum resta il server. Dioxus si monta sopra con un'estensione del router: nessun secondo processo, nessun proxy.

**Terminale**:

```bash
curl -s http://127.0.0.1:8080/api/list_tickets
```

## Blocco 3 — Dioxus (9')

**Mostrare** `crates/app/src/routes.rs`:

1. `enum Route` con `#[layout(Layout)]` e `Outlet`.
2. `use_signal` per i campi del form.
3. `use_server_future(list_tickets)` per i dati iniziali.

**Da dire**: `rsx!` è una macro, non un template. Se sbagli un nome di attributo, lo scopri compilando.

**Live**: scrivere nel form, mostrare che lo stato è reattivo senza rete.

## Blocco 4 — Fullstack (8')

**Mostrare** `crates/app/Cargo.toml`, sezione `[features]`:

```toml
web = ["dioxus/web"]
server = ["dioxus/server", "dep:axum", "dep:tokio", "dep:sqlx", ...]
```

**Da dire**: stesso crate, due binari. Il codice server-only è dietro `#[cfg(feature = "server")]`.

**Mostrare** `crates/app/src/server/tickets.rs`:

```rust
#[post("/api/create_ticket")]
pub async fn create_ticket(input: NewTicket) -> ServerFnResult<Ticket> {
    Ok(insert_ticket(input).await?)
}
```

**Da dire**: il client chiama `create_ticket(...)` come una funzione normale. Il macro genera lo stub HTTP.

**Punto forte**: aprire DevTools → Network, creare un ticket, mostrare la POST reale.

## Blocco 5 — Demo end-to-end (6')

1. **Login**: cliccare "Accedi" → Rauthy → `user@localhost` / `user` → si torna su `/tickets`.
2. **SSR**: disabilitare JavaScript nel browser, ricaricare. La lista è ancora lì.
3. **Hydration**: riabilitare JS, ricaricare, il form torna interattivo.
4. **Create**: inserire un ticket, mostrarlo comparire in lista.
5. **Errore tipizzato**: inviare titolo vuoto dal form → messaggio in pagina.
6. **Navigazione**: cliccare un ticket, URL cambia, nessun reload.
7. **Hot reload** (se resta tempo): cambiare un testo in `routes.rs`, salvare, mostrare l'aggiornamento.

Senza sessione la server function risponde `401` con payload tipizzato:

```bash
curl -s -X POST http://127.0.0.1:8080/api/create_ticket \
  -H 'Content-Type: application/json' \
  -d '{"input":{"title":"","body":""}}'
```

Per il `422` di validazione usare il form nel browser (la sessione è nel cookie).

## Blocco 6 — OIDC e sessioni (4')

**Mostrare** `crates/app/src/main.rs`:

```rust
.route("/auth/login", get(server::auth::login))
.route("/auth/callback", get(server::auth::callback))
.route("/auth/logout", get(server::auth::logout))
```

**Mostrare** `crates/app/src/server/auth.rs`, in particolare:

1. `init()`: discovery da `OIDC_ISSUER`.
2. `login()`: state, nonce e PKCE challenge.
3. `callback()`: scambio code, verifica ID token, `create_session`.
4. `require_session()`: usata dalle server function dei ticket.

**Mostrare** `crates/app/migrations/0002_auth.sql` (`sessions`, `oidc_login_states`)
e `rauthy/bootstrap/clients.json` (client `demo`, redirect URI).

**Live**: aprire DevTools → Network, fare logout/login e mostrare:

1. `302` da `/auth/login` verso Rauthy.
2. Redirect su `/auth/callback?code=...&state=...`.
3. `Set-Cookie: demo_session=...; HttpOnly; SameSite=Lax`.
4. `GET /api/me` che restituisce l'utente.

**Da dire**: il token OIDC non arriva mai al browser; il client usa solo il cookie
di sessione. La sessione vive su Postgres e scade dopo 8 ore. Senza cookie le
server function rispondono `401`.

**Limiti dichiarati**: niente autorizzazione fine-grained, refresh token o logout
federato.

## Frasi chiave

- "Un tipo, dal database al DOM."
- "Il server non è un dettaglio: è lo stesso codice, compilato due volte."
- "L'errore non è una stringa: è un dato che il client sa leggere."
- "OIDC delega l'identità; la sessione resta tua."

## Fallback

Se la demo live si rompe:

1. Chiudere il terminale, aprire la registrazione.
2. Dire: "ve lo mostro registrato, così non perdiamo tempo".
3. Riprendere dalla slide successiva.

Non debuggare a palco. Mai.
