mod api_error;
mod app;
mod auth;
mod layout;
mod pages;
mod routes;
mod server;

use app::App;

#[cfg(feature = "server")]
#[tokio::main]
async fn main() {
    use dioxus::server::{DioxusRouterExt, ServeConfig};

    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    let pool = server::db::connect(&database_url)
        .await
        .expect("connect to database");
    server::db::migrate(&pool).await.expect("run migrations");

    server::auth::init()
        .await
        .expect("initialize OIDC (Rauthy reachable and OIDC_* env set)");

    let address = dioxus_cli_config::fullstack_address_or_localhost();

    let router = axum::Router::new()
        .route("/auth/login", axum::routing::get(server::auth::login))
        .route("/auth/callback", axum::routing::get(server::auth::callback))
        .route("/auth/logout", axum::routing::get(server::auth::logout))
        .serve_dioxus_application(ServeConfig::new(), App)
        .into_make_service();

    let listener = tokio::net::TcpListener::bind(address)
        .await
        .expect("failed to bind address");

    axum::serve(listener, router).await.expect("server error");
}

#[cfg(not(feature = "server"))]
fn main() {
    dioxus::launch(App);
}
