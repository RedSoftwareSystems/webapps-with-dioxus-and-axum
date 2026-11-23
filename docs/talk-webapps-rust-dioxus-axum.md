# Webapps in Rust con Dioxus e Axum

Scaletta del talk.

| Campo | Valore |
|-------|--------|
| Titolo | Webapps in Rust con Dioxus e Axum |
| Durata | 45 minuti (≈40 di contenuto + Q&A) |
| Livello | Intermedio — si assume Rust base, non si assume esperienza web |
| Formato | Slide + demo live, con fallback registrato |
| Stack di riferimento | Dioxus 0.7, Axum 0.8, `sqlx` 0.9, `openidconnect` 4, `tower-http` |

## Obiettivi

Al termine il pubblico deve sapere:

1. Come si struttura un backend Axum (router, state, errori, middleware).
2. Come funziona il modello di UI di Dioxus 0.7 (componenti, signal, routing).
3. Come i due si combinano in un'app fullstack: server functions, SSR, hydration.
4. Come integrare OpenID Connect in un'app fullstack Rust: authorization code + PKCE, sessioni server-side, server function protette.
5. Quali sono i costi reali dello stack (compile time, WASM, ecosistema).

## Scaletta

| # | Blocco | Min | Contenuto |
|---|--------|-----|-----------|
| 1 | Perché Rust nel web | 4 | Il problema: due linguaggi, due modelli, due bug. Cosa cambia con un solo stack end-to-end. Cosa *non* risolve (compile time, ecosistema, WASM). |
| 2 | Axum: il backend | 7 | `Router`, handler, extractors, `State`, middleware `tower`/`tower-http`, errori tipizzati. Live: 3 endpoint + `/health`. |
| 3 | Dioxus 0.7: la UI | 9 | `rsx!`, componenti, props, `Signal`/`use_signal`, `use_memo`, `use_resource`, `Routable`. Live: lista + form reattivo. |
| 4 | Fullstack: unire i due | 8 | Struttura del workspace, feature `server`/`web`, `#[server]`/`#[post]`, hydration e `use_server_future`, il confine client/server. Come Axum resta il server (router esteso/mergiato). |
| 5 | Demo end-to-end | 6 | Flusso completo: login OIDC → form → server fn → DB (`sqlx`) → render SSR → idratazione → navigazione client-side. |
| 6 | OIDC e sessioni | 4 | Authorization code + PKCE, state/nonce, callback, ID token, sessione su Postgres, cookie, server function protette. |
| 7 | Oltre la demo | 2 | Errori, testing, `dx bundle`, dimensione WASM, deploy single-binary. |
| 8 | Q&A | 2–5 | Buffer. |

Totale contenuto: ~40 min + Q&A.

## Dettaglio blocchi

### 1. Intro — Perché Rust nel web (4')

- Perché un talk: la webapp tipica ha 2 codebase, 2 set di tipi, 2 modi di sbagliare.
- Tesi: Rust fullstack = un tipo condiviso dal DB al DOM.
- Onestà: compile time (cold build minuti, loop incrementale ~1 s su app piccola), ecosistema UI più giovane, WASM ~700 KB gz vs ~250 KB Angular (no code splitting per rotta).
- Mappa del talk (1 slide).

### 2. Axum — il backend (7')

- `Router` + `get`/`post`, path params, `Json<T>`.
- `State` e `AppState` (pool DB, config).
- Errori: `IntoResponse` custom + `thiserror` → risposte JSON coerenti.
- Middleware: `TraceLayer`, `CorsLayer`, timeout.
- Demo: `GET /api/health`, `GET /api/items`, `POST /api/items`.
- Slide "perché Axum": tower ecosystem, zero-magic, composabile.

### 3. Dioxus 0.7 — la UI (9')

- `rsx!` come macro, non template language: è Rust, quindi type-checked.
- Componenti = funzioni `#[component]`, props owned + `PartialEq`.
- Reattività fine-grained: `Signal`, `.read()`/`.write()`, `use_memo`, `use_resource`.
- Routing: enum `Routable`, `#[layout]`, `Outlet`.
- Demo: contatore → lista → form con validazione client.
- Slide: "cosa NON è" (non è React con Rust sopra; niente VDOM diff globale).

### 4. Fullstack — unire i due (8')

- Struttura del workspace: `crates/app` (binario fullstack), `crates/shared-types` (DTO), `crates/demo-ui` (componenti presentazionali).
- Dentro `app`: `routes.rs` e `pages/` sono condivisi; `server/` è solo server, dietro `#[cfg(feature = "server")]`.
- Split in due binari via feature flags: `server` vs `web`.
- `#[server]` / `#[post]`: stessa firma, endpoint generato, client stub tipizzato.
- Hydration: HTML dal server, poi il client prende il controllo. Regola d'oro: primo render identico.
- `use_server_future` vs `use_resource` (dati già presenti al primo paint).
- Codice browser-only solo in `use_effect`.
- Come convivono: Axum come server reale, Dioxus montato sopra; API pubbliche e server fn nello stesso router.
- Slide: diagramma richiesta SSR → hydrate → server fn.

### 5. Demo end-to-end (6')

App minima ma completa (es. "ticket/note"):

1. `dx serve` → SSR visibile con JS disabilitato.
2. Login OIDC → Rauthy → callback → sessione.
3. Form → server fn → `sqlx` → insert.
4. Navigazione client-side senza reload.
5. Un errore di validazione server-side che arriva tipizzato al client.
6. (Se tempo) hot reload: modifica UI, si vede subito.

### 6. OIDC e sessioni (4')

- Perché OIDC: l'identità è delegata a un provider esterno, la demo non gestisce password.
- Flusso authorization code + PKCE: `/auth/login` genera state, nonce e code challenge; Rauthy autentica; `/auth/callback` scambia il code e verifica l'ID token.
- Discovery da `OIDC_ISSUER`; client `demo` configurato in `rauthy/bootstrap/clients.json`.
- Sessione server-side su Postgres (`sessions`), cookie `HttpOnly` + `SameSite=Lax`; `oidc_login_states` conserva nonce e PKCE verifier una sola volta.
- Le server function chiamano `require_session`; la UI usa `current_user` (`/api/me`). Senza sessione: `401` con errore tipizzato.
- Confine dichiarato: niente autorizzazione fine-grained, refresh token o logout federato. Rauthy in modalità test è infrastruttura della demo.

### 7. Oltre la demo (2')

- ID: UUIDv7 per chiavi DB, v4 per token/URL pubblici.
- Testing: unit sui handler, test sui componenti, e2e.
- Build: `dx bundle`, `wasm-opt`, profilo release, asset embedded → un binario.
- Deploy: Docker / fly.io / VPS, un solo artefatto.
- **Fuori scope, dichiarato**: autorizzazione fine-grained, deploy reale, CI, osservabilità, test e2e nel browser.

## Cose da preparare prima

- **Demo repo**: scaffolding fatto (workspace: `crates/app`, `crates/shared-types`, `crates/demo-ui`). OIDC implementato in `crates/app/src/server/auth.rs`; Rauthy in modalità test crea `user@localhost` / `user` e il client OIDC `demo`.
- **Fallback**: registrazione demo + branch `demo-final` taggato, se live fallisce.
- **Slide "confronti"**: Leptos/Yew una riga ciascuno, senza flame.
- **Verifica API**: controllare nei docs 0.7 l'API esatta per estendere il router Axum di Dioxus prima di metterla in slide.
- **Domande su auth**: risposta pronta sul flusso implementato (PKCE, state/nonce, sessione DB) e sui limiti dichiarati (autorizzazione fine-grained, refresh token, logout federato).

## Stato

- [x] Scaletta approvata
- [x] OIDC implementato e documentato
- [x] Scaffolding progetto demo
- [x] Slide
- [ ] Registrazione fallback
