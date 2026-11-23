use dioxus::prelude::*;
use shared_types::AuthUser;

#[cfg(feature = "server")]
use crate::server::auth::user_from_cookies;
#[cfg(feature = "server")]
use axum_extra::extract::CookieJar;

/// Returns the logged-in user, or `None` when there is no valid session.
#[get("/api/me", cookies: CookieJar)]
pub async fn current_user() -> ServerFnResult<Option<AuthUser>> {
    Ok(user_from_cookies(&cookies).await?)
}
