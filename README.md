# Webapps in Rust con Dioxus e Axum

Demo del talk: una webapp fullstack in Rust, con Axum come server e Dioxus per la UI.

- **SSR + hydration**: la pagina arriva già renderizzata dal server, poi diventa interattiva.
- **Server functions**: una funzione Rust, due lati. Il client chiama, il server esegue.
- **Postgres** con `sqlx` e migrazioni embedded.
- **Errori tipizzati**: il client riceve dati strutturati, non stringhe.
- **Login OIDC** con Rauthy (modalità test) e sessioni server-side su Postgres.

## Prerequisiti

| Strumento | Versione usata |
|-----------|----------------|
| Rust | 1.95 |
| Dioxus CLI (`dx`) | 0.7.10 |
| Docker | qualsiasi recente |
| Target wasm | `rustup target add wasm32-unknown-unknown` |

## Avvio

Il devcontainer avvia già `db` (Postgres) e `rauthy` (IdP OIDC di test).
Dopo una modifica a `.devcontainer/compose.yaml` serve **rebuild/reopen** del
devcontainer, altrimenti i nuovi servizi non partono.

```bash
# Dev server (SSR + hot reload)
dx serve -p app
```

Apri <http://localhost:8080>.

- `/` è la pagina con il logo.
- `/tickets` richiede il login: usa `user@localhost` / `user`.
- Rauthy è su <https://rauthy.localhost:8443> (certificato self-signed: accetta
  l'avviso del browser). Il client OIDC si chiama `demo`.
- La password admin casuale di Rauthy compare una sola volta nei log:
  `docker compose -f .devcontainer/compose.yaml logs rauthy`.

Le migrazioni girano all'avvio del server: nessun passaggio manuale.
Le variabili `DATABASE_URL` e `OIDC_*` sono già impostate dal devcontainer.

### Reset del database di Rauthy

Utente e client OIDC sono creati al primo avvio, solo su un database Rauthy
vuoto. Per riapplicare `rauthy/bootstrap/*.json`:

```bash
docker compose -f .devcontainer/compose.yaml down -v
```

**Attenzione:** rimuove tutti i volumi del progetto devcontainer (Postgres,
Rauthy, cache Cargo e target), non solo i dati di Rauthy.

## Struttura

```
crates/
  app/                  # binario fullstack: Axum + Dioxus
    src/main.rs         # entry: serve (server) / launch (web)
    src/routes.rs       # solo enum Routable
    src/layout.rs       # header, nav, outlet
    src/pages.rs
    src/pages/          # home, tickets, ticket_detail
    src/auth.rs         # server fn client-visible: current_user
    src/server/         # solo server: db, errori, auth OIDC, server functions
      auth.rs           # discovery OIDC, login, callback, sessioni
      db.rs             # pool Postgres e migrazioni
      error.rs          # AppError -> risposta tipizzata
      tickets.rs        # server function protette da sessione
    migrations/         # SQL embedded nel binario (ticket + auth)
  shared-types/         # DTO serde condivisi client/server
  demo-ui/              # componenti presentazionali, zero logica
rauthy/bootstrap/       # utente e client OIDC creati al primo avvio
.devcontainer/          # compose con app, db, rauthy
docker/compose.yaml     # stack alternativo: Postgres + Rauthy
```

## Comandi

```bash
# test (i test di integrazione usano DATABASE_URL del devcontainer)
cargo test --features server

# fuori dal devcontainer usare localhost al posto di db
DATABASE_URL=postgres://demo:demo@localhost:5432/demo cargo test --features server

# solo compilazione, senza database
cargo check -p app --features server
cargo check -p app --features web --target wasm32-unknown-unknown

# bundle di produzione
dx bundle -p app --platform web
```

## API

| Metodo | Path | Descrizione |
|--------|------|-------------|
| `GET` | `/auth/login` | redirect a Rauthy (PKCE + state + nonce) |
| `GET` | `/auth/callback` | scambio code, sessione, cookie |
| `GET` | `/auth/logout` | cancella sessione e cookie |
| `GET` | `/api/me` | utente corrente, oppure `null` |
| `GET` | `/api/list_tickets` | lista dei ticket (richiede sessione) |
| `POST` | `/api/create_ticket` | crea un ticket (richiede sessione) |

## Flusso OIDC

1. `GET /auth/login` → redirect a Rauthy con `state`, `nonce` e PKCE.
2. Rauthy autentica l'utente (`user@localhost` / `user` in modalità test).
3. `GET /auth/callback` → scambio del code, verifica dell'ID token, creazione
   della sessione su Postgres.
4. Il browser riceve il cookie `demo_session` (`HttpOnly`, `SameSite=Lax`).
5. Le server function chiamano `require_session`; `/api/me` espone l'utente
   corrente alla UI.

File coinvolti:

- `crates/app/src/server/auth.rs` — discovery, login, callback, sessioni.
- `crates/app/src/auth.rs` — server function `current_user`.
- `crates/app/migrations/0002_auth.sql` — tabelle `sessions` e `oidc_login_states`.
- `rauthy/bootstrap/clients.json` — client `demo` e redirect URI.

Il token OIDC non viene mai inviato al browser: il client usa solo il cookie di
sessione. La sessione scade dopo 8 ore; lo stato di login monouso dopo 10 minuti.

Senza sessione le server function dei ticket rispondono `401` con payload
tipizzato:

```json
{
  "code": 401,
  "data": {
    "ServerError": {
      "message": "Sessione mancante",
      "code": 401,
      "details": { "code": "unauthorized", "message": "Sessione mancante" }
    }
  }
}
```

Esempio di errore di validazione (titolo vuoto) → `422` con
`details.code = "validation"`.

## Note

- `OIDC_ISSUER` deve includere il path dell'issuer Rauthy:
  `https://rauthy.localhost:8443/auth/v1/` (Rauthy pubblica l'issuer con `/auth/v1/`).
- `rauthy.localhost` funziona sia nel browser (`*.localhost` → `127.0.0.1`) sia
  nei container (alias di rete Compose): stesso issuer per entrambi i lati.
- Solo sviluppo: `LOCAL_TEST=true` usa la config demo di Rauthy,
  `OIDC_INSECURE_TLS=true` accetta il certificato self-signed e il cookie di
  sessione non ha `Secure`. In produzione servono TLS reale, cookie `Secure` e
  una config Rauthy non-demo.
- `uuid` ha la feature `js` attiva: senza, il target `wasm32-unknown-unknown` non compila.
- Le server function usano `#[get("/api/...")]` / `#[post("/api/...")]` con path espliciti. Con `#[server]` il path include un hash della firma, comodo per evitare collisioni ma scomodo da chiamare a mano.
- `sqlx` usa query runtime, non le macro `query!`: si compila senza database acceso. Il prezzo è nessuna verifica SQL a compile time.
