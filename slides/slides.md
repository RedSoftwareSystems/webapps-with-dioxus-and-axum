---
marp: true
theme: default
paginate: true
size: 16:9
header: 'Webapps in Rust con Dioxus e Axum'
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

## con Dioxus e Axum

Un tipo, dal database al DOM.

<!--
Durata: 45 minuti.
Regola: mai debuggare a palco. Se qualcosa si rompe, parte la registrazione.
-->

---

# Di cosa parliamo

1. Perché Rust nel web
2. Axum: il backend
3. Dioxus 0.7: la UI
4. Fullstack: unire i due
5. Demo end-to-end
6. OIDC e sessioni
7. Oltre la demo


---

<!-- _class: lead -->

# 1 · Perché Rust nel web

<!-- 4 minuti -->

---

# La webapp tipica

```
  TypeScript  ──►  JSON  ──►  Rust
      │                        │
   tipi UI                 tipi DB
      │                        │
      └──── due modelli ───────┘
```

- Due codebase, due set di tipi, due modi di sbagliare.
- Il contratto tra i due è... una convenzione.
- Il bug di tipo lo scopri in produzione.

---

# Cosa cambia

```rust
// shared-types/src/lib.rs
#[derive(Serialize, Deserialize)]
pub struct Ticket {
    pub id: Uuid,
    pub title: String,
    pub done: bool,
}
```

- Lo stesso tipo compila sul server **e** nel browser.
- Cambi un campo: il compilatore ti elenca tutti i punti da sistemare.
- Nessun codegen, nessun schema da tenere allineato.

---

# Cosa *non* risolve

| Costo | Realtà |
|-------|--------|
| Compile time | Cold: minuti (tsc: secondi). Loop incrementale: ~1 s, hot reload RSX sub-second |
| Ecosistema UI | Più giovane di React |
| WASM | ~700 KB gz vs ~250 KB Angular; no code splitting per rotta |
| Assunzioni | Meno Rust dev che TS dev |

---

<!-- _class: lead -->

# 2 · Axum: il backend

<!-- 7 minuti -->

---

# Axum in tre concetti

```rust
let app = Router::new()
    .route("/api/health", get(health))
    .route("/api/tickets", get(list).post(create))
    .with_state(state);

axum::serve(listener, app).await?;
```

- **Router**: composizione, non configurazione.
- **Handler**: una funzione async, niente trait da implementare.
- **Extractor**: i parametri arrivano dai tipi della firma.

---

# Handler ed extractor

```rust
async fn create(
    State(pool): State<PgPool>,
    Json(input): Json<NewTicket>,
) -> Result<Json<Ticket>, AppError> {
    let ticket = insert(&pool, input).await?;
    Ok(Json(ticket))
}
```

- `State` → pool, config, qualunque cosa.
- `Json<T>` → body deserializzato, o `400` automatico.
- Il tipo di ritorno *è* la risposta.

---

# Errori: il tipo decide lo status

```rust
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        (self.status(), Json(self.api_error())).into_response()
    }
}
```

| Variante | Status | Payload |
|----------|--------|---------|
| `Validation` | 422 | messaggio per l'utente |
| `NotFound` | 404 | messaggio per l'utente |
| `Database` | 500 | `"Errore interno"` |

> I dettagli interni non escono dal server.

---

# Perché Axum

- Costruito su `tower`: middleware componibili, non un framework a sé.
- Zero magia: quello che leggi è quello che gira.
- È il server che Dioxus usa sotto il cofano.

> Non devi scegliere tra Axum e Dioxus: sono lo stesso stack.

---

<!-- _class: lead -->

# 3 · Dioxus 0.7: la UI

<!-- 9 minuti -->

---

# `rsx!` è una macro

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

- Non è un template language: è Rust.
- Attributo sbagliato? Errore di compilazione.
- `if`, `for`, `match` sono quelli veri.

---

# Componenti e stato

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

- Componente = funzione con `#[component]`.
- `Signal`: legge e scrive, e chi legge si ri-renderizza.
- Niente `setState`, niente dipendenze da dichiarare.

---

# Routing tipizzato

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

- Le route sono un `enum`: il compilatore sa quali esistono.
- `Link { to: Route::Home {} }` non può puntare a una pagina inesistente.
- `Outlet` per i layout condivisi.

---

# Cosa *non* è Dioxus

- Non è "React con Rust sopra": niente VDOM diff globale.
- Non è un framework solo web: stesso codice per desktop e mobile.
- Non è magia: se il primo render server e client divergono, l'hydration si rompe.

> Regola d'oro: il primo render deve essere identico.

---

<!-- _class: lead -->

# 4 · Fullstack: unire i due

<!-- 8 minuti -->

---

# Un crate, due binari

```toml
[features]
web    = ["dioxus/web"]
server = ["dioxus/server", "dep:axum", "dep:tokio", "dep:sqlx"]
```

- `dx serve` compila **entrambi**.
- Il codice server-only è dietro `#[cfg(feature = "server")]`.
- `sqlx` non entra mai nel bundle WASM.

---

# Struttura del workspace

```
crates/
  app/                  # binario fullstack
    src/main.rs         # Axum + Dioxus
    src/routes.rs       # enum Route
    src/pages/          # UI condivisa
    src/auth.rs         # current_user (client-visible)
    src/server/         # solo server: db, errori, auth OIDC
    migrations/         # SQL embedded
  shared-types/         # DTO serde
  demo-ui/              # componenti presentazionali
rauthy/bootstrap/       # utente + client OIDC
```

- `app` compila due volte: `web` e `server`.
- `shared-types` è l'unico contratto tra i due lati.
- `server/` non entra mai nel bundle WASM.

---

# Axum resta il server

```rust
let router = axum::Router::new()
    .serve_dioxus_application(ServeConfig::new(), App)
    .into_make_service();
```

- Un solo processo, un solo origin, un solo deploy.
- Le tue route Axum e le server function convivono.
- Nessun proxy, nessun CORS.

---

# Server functions

```rust
#[post("/api/create_ticket")]
pub async fn create_ticket(input: NewTicket) -> ServerFnResult<Ticket> {
    Ok(insert_ticket(input).await?)
}
```

Sul client:

```rust
let ticket = create_ticket(input).await?;
```

- Stessa firma, due implementazioni generate dal macro.
- Il client fa una POST vera: guardala in DevTools.

<!--
Nella demo la funzione ha anche `cookies: CookieJar` e chiama
`require_session` prima del DB. Il client non cambia firma: passa solo `input`.
Dettaglio auth: blocco 6.
-->

---

# SSR → hydration

```
  GET /tickets              ┌──────────────┐
  ────────────────────────► │  Axum + SSR  │
                            └──────┬───────┘
                                   │ HTML già renderizzato
                                   ▼
                            ┌──────────────┐
                            │   Browser    │
                            └──────┬───────┘
                                   │ wasm + eventi
                                   ▼
                            ┌──────────────┐
                            │  interattivo │
                            └──────────────┘
```

- Con JS disabilitato la pagina **c'è già** (sessione attiva).
- `use_server_future` mette i dati nell'HTML iniziale.

---

<!-- _class: lead -->

# 5 · Demo end-to-end

<!-- 6 minuti -->

---

# Cosa guardare

1. **Home**: SSR della pagina con il logo.
2. **Login**: `/auth/login` → Rauthy (`user@localhost` / `user`) → callback → cookie.
3. **SSR**: JS off, `/tickets` ha già la lista.
4. **Hydration**: JS on, il form torna vivo.
5. **Create**: form → server fn → Postgres → lista.
6. **Errore**: titolo vuoto → messaggio in pagina.
7. **Navigazione**: client-side, nessun reload.
8. **Sessione**: `/api/me` e `401` senza cookie.

---

# L'errore è un dato

```json
{
  "code": 422,
  "data": {
    "ServerError": {
      "message": "Il titolo è obbligatorio",
      "code": 422,
      "details": {
        "code": "validation",
        "message": "Il titolo è obbligatorio"
      }
    }
  }
}
```

- `details` trasporta il payload tipizzato.
- Il client decodifica in `ApiError`, non in una stringa.

---

<!-- _class: lead -->

# 6 · OIDC e sessioni

<!-- 4 minuti -->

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
   │◄── cookie sessione ─                       │
```

- `state` e `nonce` salvati in `oidc_login_states`, monouso.
- L'ID token è verificato prima di creare la sessione.
- Nessuna password nel database della demo.

---

# Login e callback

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

- Sessione su Postgres, non nel token.
- Cookie `HttpOnly` + `SameSite=Lax`.

---

# Sessione e server function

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

- Il client non vede mai il token OIDC: solo il cookie di sessione.
- Senza sessione: `401` con payload tipizzato.
- Fuori scope: autorizzazione fine-grained, refresh token, logout federato.

---

<!-- _class: lead -->

# 7 · Oltre la demo

<!-- 2 minuti -->

---

# Numeri reali

| Artefatto | Debug | Release |
|-----------|-------|---------|
| Client (`public/`) | 53 MB | **2.5 MB** |
| WASM | — | **2.5 MB** |
| Binario server | 154 MB | **17 MB** |

- `dx bundle` fa minificazione, compressione, hashing.
- Un artefatto da deployare: il binario.

---

# Tre trappole vere

1. `uuid` su `wasm32-unknown-unknown` richiede la feature `js`.
2. `#[server]` aggiunge un hash al path: usa `#[get("/api/...")]` per path puliti.
3. `dioxus_ssr::render_element` vuole un runtime: nei test usa `VirtualDom::new`.

---

# Fuori scope, dichiarato

- **Autorizzazione fine-grained**: ruoli e permessi meritano un talk a parte.
- Refresh token e logout federato.
- Deploy reale, CI, osservabilità.
- Test e2e nel browser.

---

# Cosa portare a casa

1. Un tipo condiviso vale più di dieci convenzioni.
2. Axum e Dioxus non competono: si compongono.
3. Le server function sono solo funzioni, finché non guardi il network.
4. OIDC: identità delegata, sessione tua.
5. Gli errori tipizzati cambiano l'esperienza utente.

---

<!-- _class: lead -->
<!-- _paginate: false -->
<!-- _header: '' -->

# Domande?

Repo demo e slide:

```
github.com/RedSoftwareSystems/webapps-with-dioxus-and-axum
```
