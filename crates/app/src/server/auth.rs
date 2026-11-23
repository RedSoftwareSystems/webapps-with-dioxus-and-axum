//! OIDC login, session cookies and session storage.
//!
//! Everything here runs on the server only. The client sees the user through
//! `current_user` and the `/auth/*` routes.

use std::sync::OnceLock;

use axum::extract::Query;
use axum::response::{IntoResponse, Redirect, Response};
use axum_extra::extract::CookieJar;
use axum_extra::extract::cookie::{Cookie, SameSite};
use dioxus::prelude::*;
use openidconnect::core::{CoreAuthenticationFlow, CoreClient, CoreProviderMetadata};
use openidconnect::{
    AuthorizationCode, ClientId, CsrfToken, EndpointMaybeSet, EndpointNotSet, EndpointSet,
    IssuerUrl, Nonce, PkceCodeChallenge, PkceCodeVerifier, RedirectUrl, Scope, TokenResponse,
};
use serde::Deserialize;
use shared_types::AuthUser;
use sqlx::PgPool;
use uuid::Uuid;

use crate::server::db;
use crate::server::error::AppError;

const SESSION_COOKIE: &str = "demo_session";
const SESSION_HOURS: i64 = 8;
const LOGIN_STATE_MINUTES: i64 = 10;

struct AuthState {
    client: OidcClient,
    http_client: reqwest::Client,
}

type OidcClient = CoreClient<
    EndpointSet,
    EndpointNotSet,
    EndpointNotSet,
    EndpointNotSet,
    EndpointMaybeSet,
    EndpointMaybeSet,
>;

static AUTH: OnceLock<AuthState> = OnceLock::new();

fn env_var(name: &str) -> Result<String, AppError> {
    std::env::var(name).map_err(|_| AppError::Auth(format!("{name} non impostata")))
}

/// Discovers the provider metadata and stores the OIDC client.
///
/// Fails fast: a server started without a reachable provider could not serve
/// any authenticated request anyway.
pub async fn init() -> Result<(), AppError> {
    let issuer = env_var("OIDC_ISSUER")?;
    let client_id = env_var("OIDC_CLIENT_ID")?;
    let redirect_url = env_var("OIDC_REDIRECT_URL")?;
    let insecure_tls = std::env::var("OIDC_INSECURE_TLS").is_ok_and(|value| value == "true");

    let mut builder = reqwest::Client::builder().redirect(reqwest::redirect::Policy::none());
    if insecure_tls {
        // Local Rauthy uses a self-signed certificate. Dev only.
        builder = builder.danger_accept_invalid_certs(true);
    }

    let http_client = builder
        .build()
        .map_err(|error| AppError::Auth(format!("client HTTP OIDC: {error}")))?;

    let issuer_url = IssuerUrl::new(issuer)
        .map_err(|error| AppError::Auth(format!("OIDC_ISSUER non valido: {error}")))?;

    let metadata = CoreProviderMetadata::discover_async(issuer_url, &http_client)
        .await
        .map_err(|error| AppError::Auth(format!("OIDC discovery fallita: {error}")))?;

    let redirect_url = RedirectUrl::new(redirect_url)
        .map_err(|error| AppError::Auth(format!("OIDC_REDIRECT_URL non valido: {error}")))?;

    let client: OidcClient =
        CoreClient::from_provider_metadata(metadata, ClientId::new(client_id), None)
            .set_redirect_uri(redirect_url);

    AUTH.set(AuthState {
        client,
        http_client,
    })
    .map_err(|_| AppError::Auth("OIDC già inizializzato".to_string()))?;

    Ok(())
}

fn auth_state() -> Result<&'static AuthState, AppError> {
    AUTH.get()
        .ok_or_else(|| AppError::Auth("OIDC non inizializzato".to_string()))
}

/// Parses a session/state value. Both are UUIDv4 security tokens.
pub(crate) fn uuid_from_cookie(value: &str) -> Option<Uuid> {
    Uuid::parse_str(value)
        .ok()
        .filter(|id| id.get_version_num() == 4)
}

async fn insert_login_state(
    pool: &PgPool,
    id: Uuid,
    nonce: &str,
    verifier: &str,
) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO oidc_login_states (id, nonce, pkce_verifier, expires_at)
         VALUES ($1, $2, $3, now() + make_interval(mins => $4))",
    )
    .bind(id)
    .bind(nonce)
    .bind(verifier)
    .bind(LOGIN_STATE_MINUTES as i32)
    .execute(pool)
    .await?;

    Ok(())
}

async fn take_login_state(pool: &PgPool, id: Uuid) -> Result<Option<(String, String)>, AppError> {
    let row = sqlx::query_as::<_, (String, String)>(
        "DELETE FROM oidc_login_states
         WHERE id = $1 AND expires_at > now()
         RETURNING nonce, pkce_verifier",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    Ok(row)
}

async fn create_session(pool: &PgPool, email: &str, name: &str) -> Result<Uuid, AppError> {
    let id = Uuid::new_v4();

    sqlx::query(
        "INSERT INTO sessions (id, email, name, expires_at)
         VALUES ($1, $2, $3, now() + make_interval(hours => $4))",
    )
    .bind(id)
    .bind(email)
    .bind(name)
    .bind(SESSION_HOURS as i32)
    .execute(pool)
    .await?;

    Ok(id)
}

async fn delete_session(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    sqlx::query("DELETE FROM sessions WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;

    Ok(())
}

async fn session_user(pool: &PgPool, id: Uuid) -> Result<Option<AuthUser>, AppError> {
    let row = sqlx::query_as::<_, (String, String)>(
        "SELECT email, name FROM sessions WHERE id = $1 AND expires_at > now()",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    Ok(row.map(|(email, name)| AuthUser { email, name }))
}

async fn require_session_id(pool: &PgPool, id: Uuid) -> Result<AuthUser, AppError> {
    session_user(pool, id)
        .await?
        .ok_or_else(|| AppError::Unauthorized("Sessione non valida o scaduta".to_string()))
}

/// Validates the session cookie and returns the logged-in user.
pub async fn require_session(cookies: &CookieJar) -> Result<AuthUser, AppError> {
    let id = cookies
        .get(SESSION_COOKIE)
        .and_then(|cookie| uuid_from_cookie(cookie.value()))
        .ok_or_else(|| AppError::Unauthorized("Sessione mancante".to_string()))?;

    require_session_id(db::pool()?, id).await
}

/// Redirects the browser to Rauthy with PKCE, state and nonce.
pub async fn login() -> Result<Redirect, AppError> {
    let auth = auth_state()?;
    let state_id = Uuid::new_v4();
    let nonce = Nonce::new_random();
    let nonce_secret = nonce.secret().to_string();
    let (pkce_challenge, pkce_verifier) = PkceCodeChallenge::new_random_sha256();

    insert_login_state(db::pool()?, state_id, &nonce_secret, pkce_verifier.secret()).await?;

    let csrf = state_id.to_string();
    let (auth_url, _, _) = auth
        .client
        .authorize_url(
            CoreAuthenticationFlow::AuthorizationCode,
            move || CsrfToken::new(csrf),
            move || Nonce::new(nonce_secret),
        )
        .add_scope(Scope::new("profile".to_string()))
        .add_scope(Scope::new("email".to_string()))
        .set_pkce_challenge(pkce_challenge)
        .url();

    Ok(Redirect::temporary(auth_url.as_str()))
}

#[derive(Debug, Deserialize)]
pub struct CallbackParams {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
    error_description: Option<String>,
}

/// Exchanges the authorization code, verifies the ID token and starts a
/// database-backed session.
pub async fn callback(
    Query(params): Query<CallbackParams>,
    cookies: CookieJar,
) -> Result<Response, AppError> {
    if let Some(error) = params.error {
        let description = params
            .error_description
            .map(|description| format!(" ({description})"))
            .unwrap_or_default();

        return Err(AppError::Unauthorized(format!(
            "Login annullato: {error}{description}"
        )));
    }

    let state = params
        .state
        .ok_or_else(|| AppError::Unauthorized("Stato OIDC mancante".to_string()))?;
    let state_id = uuid_from_cookie(&state)
        .ok_or_else(|| AppError::Unauthorized("Stato OIDC non valido".to_string()))?;
    let (nonce, pkce_verifier) = take_login_state(db::pool()?, state_id)
        .await?
        .ok_or_else(|| AppError::Unauthorized("Stato OIDC scaduto".to_string()))?;
    let code = params
        .code
        .ok_or_else(|| AppError::Unauthorized("Codice OIDC mancante".to_string()))?;

    let auth = auth_state()?;
    let token_response = auth
        .client
        .exchange_code(AuthorizationCode::new(code))
        .map_err(|error| AppError::Auth(format!("richiesta token non valida: {error}")))?
        .set_pkce_verifier(PkceCodeVerifier::new(pkce_verifier))
        .request_async(&auth.http_client)
        .await
        .map_err(|error| AppError::Auth(format!("scambio codice fallito: {error}")))?;

    let id_token = token_response
        .id_token()
        .ok_or_else(|| AppError::Auth("risposta token senza id_token".to_string()))?;
    let id_token_verifier = auth.client.id_token_verifier();
    let claims = id_token
        .claims(&id_token_verifier, &Nonce::new(nonce))
        .map_err(|error| AppError::Auth(format!("ID token non valido: {error}")))?;

    let email = claims
        .email()
        .map(|email| email.as_str().to_string())
        .ok_or_else(|| AppError::Auth("ID token senza email".to_string()))?;
    let name = email
        .split('@')
        .next()
        .unwrap_or(email.as_str())
        .to_string();

    let session_id = create_session(db::pool()?, &email, &name).await?;

    let cookie = Cookie::build((SESSION_COOKIE, session_id.to_string()))
        .path("/")
        .http_only(true)
        .same_site(SameSite::Lax)
        .build();

    Ok((cookies.add(cookie), Redirect::to("/tickets")).into_response())
}

/// Deletes the server-side session and clears the cookie.
pub async fn logout(cookies: CookieJar) -> Result<Response, AppError> {
    if let Some(id) = cookies
        .get(SESSION_COOKIE)
        .and_then(|cookie| uuid_from_cookie(cookie.value()))
    {
        delete_session(db::pool()?, id).await?;
    }

    let cookies = cookies.remove(Cookie::build(SESSION_COOKIE).path("/").build());

    Ok((cookies, Redirect::to("/")).into_response())
}

pub async fn user_from_cookies(cookies: &CookieJar) -> Result<Option<AuthUser>, AppError> {
    let Some(id) = cookies
        .get(SESSION_COOKIE)
        .and_then(|cookie| uuid_from_cookie(cookie.value()))
    else {
        return Ok(None);
    };

    session_user(db::pool()?, id).await
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn setup() -> Option<PgPool> {
        let Ok(database_url) = std::env::var("DATABASE_URL") else {
            eprintln!("skipping: DATABASE_URL is not set");
            return None;
        };

        let pool = db::connect(&database_url)
            .await
            .expect("connect to database");
        db::migrate(&pool).await.expect("migrate");

        Some(pool)
    }

    #[test]
    fn accepts_v4_session_ids() {
        let id = Uuid::new_v4();

        assert_eq!(uuid_from_cookie(&id.to_string()), Some(id));
    }

    #[test]
    fn rejects_non_uuid_and_non_v4_values() {
        assert_eq!(uuid_from_cookie("not-a-uuid"), None);
        assert_eq!(uuid_from_cookie(&Uuid::now_v7().to_string()), None);
    }

    #[tokio::test]
    async fn missing_session_cookie_is_unauthorized() {
        let error = require_session(&CookieJar::new())
            .await
            .expect_err("missing cookie must be rejected");

        assert!(matches!(error, AppError::Unauthorized(_)));
    }

    #[tokio::test]
    async fn session_roundtrip_and_delete() {
        let Some(pool) = setup().await else {
            return;
        };

        let email = format!("session-{}@localhost", Uuid::new_v4());
        let id = create_session(&pool, &email, "session")
            .await
            .expect("create session");

        let user = require_session_id(&pool, id).await.expect("valid session");
        assert_eq!(user.email, email);

        delete_session(&pool, id).await.expect("delete session");
        let error = require_session_id(&pool, id)
            .await
            .expect_err("deleted session must be rejected");

        assert!(matches!(error, AppError::Unauthorized(_)));
    }

    #[tokio::test]
    async fn expired_sessions_are_rejected() {
        let Some(pool) = setup().await else {
            return;
        };

        let email = format!("expired-{}@localhost", Uuid::new_v4());
        let id = create_session(&pool, &email, "expired")
            .await
            .expect("create session");

        sqlx::query("UPDATE sessions SET expires_at = now() - interval '1 minute' WHERE id = $1")
            .bind(id)
            .execute(&pool)
            .await
            .expect("expire session");

        assert_eq!(session_user(&pool, id).await.expect("query session"), None);
    }

    #[tokio::test]
    async fn login_state_can_be_used_once() {
        let Some(pool) = setup().await else {
            return;
        };

        let id = Uuid::new_v4();
        insert_login_state(&pool, id, "nonce", "verifier")
            .await
            .expect("insert state");

        let taken = take_login_state(&pool, id).await.expect("take state");
        assert_eq!(taken, Some(("nonce".to_string(), "verifier".to_string())));

        assert_eq!(take_login_state(&pool, id).await.expect("take again"), None);
    }
}
