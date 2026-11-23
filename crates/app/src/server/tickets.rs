use dioxus::prelude::*;
use shared_types::{NewTicket, Ticket};

#[cfg(feature = "server")]
use crate::server::auth::require_session;
#[cfg(feature = "server")]
use crate::server::error::AppError;
#[cfg(feature = "server")]
use axum_extra::extract::CookieJar;

#[cfg(feature = "server")]
const MAX_TITLE_LEN: usize = 120;

#[cfg(feature = "server")]
#[derive(sqlx::FromRow)]
struct TicketRow {
    id: uuid::Uuid,
    title: String,
    body: String,
    done: bool,
}

#[cfg(feature = "server")]
impl From<TicketRow> for Ticket {
    fn from(row: TicketRow) -> Self {
        Self {
            id: row.id,
            title: row.title,
            body: row.body,
            done: row.done,
        }
    }
}

#[cfg(feature = "server")]
fn validate(input: &NewTicket) -> Result<(), AppError> {
    let title = input.title.trim();

    if title.is_empty() {
        return Err(AppError::Validation("Il titolo è obbligatorio".to_string()));
    }

    if title.chars().count() > MAX_TITLE_LEN {
        return Err(AppError::Validation(format!(
            "Il titolo non può superare {MAX_TITLE_LEN} caratteri"
        )));
    }

    Ok(())
}

#[cfg(feature = "server")]
async fn fetch_tickets() -> Result<Vec<Ticket>, AppError> {
    use crate::server::db;

    let rows = sqlx::query_as::<_, TicketRow>(
        "SELECT id, title, body, done FROM tickets ORDER BY created_at DESC",
    )
    .fetch_all(db::pool()?)
    .await?;

    Ok(rows.into_iter().map(Ticket::from).collect())
}

#[cfg(feature = "server")]
async fn insert_ticket(input: NewTicket) -> Result<Ticket, AppError> {
    use crate::server::db;

    validate(&input)?;

    let row = sqlx::query_as::<_, TicketRow>(
        "INSERT INTO tickets (id, title, body) VALUES ($1, $2, $3) RETURNING id, title, body, done",
    )
    .bind(uuid::Uuid::now_v7())
    .bind(input.title.trim())
    .bind(&input.body)
    .fetch_one(db::pool()?)
    .await?;

    Ok(Ticket::from(row))
}

#[get("/api/list_tickets", cookies: CookieJar)]
pub async fn list_tickets() -> ServerFnResult<Vec<Ticket>> {
    require_session(&cookies).await?;

    Ok(fetch_tickets().await?)
}

#[post("/api/create_ticket", cookies: CookieJar)]
pub async fn create_ticket(input: NewTicket) -> ServerFnResult<Ticket> {
    require_session(&cookies).await?;

    Ok(insert_ticket(input).await?)
}

#[cfg(all(test, feature = "server"))]
mod tests {
    use super::*;
    use shared_types::ApiErrorCode;

    async fn setup() -> Option<()> {
        let Ok(database_url) = std::env::var("DATABASE_URL") else {
            eprintln!("skipping: DATABASE_URL is not set");
            return None;
        };

        let pool = crate::server::db::connect(&database_url)
            .await
            .expect("connect to database");
        crate::server::db::migrate(&pool).await.expect("migrate");

        Some(())
    }

    #[tokio::test]
    async fn create_then_list_returns_the_new_ticket() {
        if setup().await.is_none() {
            return;
        }

        let created = insert_ticket(NewTicket {
            title: "integration test".to_string(),
            body: "created by cargo test".to_string(),
        })
        .await
        .expect("create ticket");

        let all = fetch_tickets().await.expect("list tickets");

        assert!(all.iter().any(|ticket| ticket.id == created.id));
    }

    #[tokio::test]
    async fn blank_title_is_rejected() {
        if setup().await.is_none() {
            return;
        }

        let error = insert_ticket(NewTicket {
            title: "   ".to_string(),
            body: String::new(),
        })
        .await
        .expect_err("validation should fail");

        assert!(matches!(error, AppError::Validation(_)));
    }

    #[tokio::test]
    async fn too_long_title_is_rejected() {
        if setup().await.is_none() {
            return;
        }

        let error = insert_ticket(NewTicket {
            title: "x".repeat(MAX_TITLE_LEN + 1),
            body: String::new(),
        })
        .await
        .expect_err("validation should fail");

        assert!(matches!(error, AppError::Validation(_)));
    }

    #[tokio::test]
    async fn unauthenticated_server_functions_are_rejected() {
        let create_error = create_ticket(NewTicket {
            title: "ticket senza sessione".to_string(),
            body: String::new(),
        })
        .await
        .expect_err("create_ticket must require a session");

        assert_eq!(
            crate::api_error::api_error(&create_error).code,
            ApiErrorCode::Unauthorized
        );

        let list_error = list_tickets()
            .await
            .expect_err("list_tickets must require a session");

        assert_eq!(
            crate::api_error::api_error(&list_error).code,
            ApiErrorCode::Unauthorized
        );
    }
}
