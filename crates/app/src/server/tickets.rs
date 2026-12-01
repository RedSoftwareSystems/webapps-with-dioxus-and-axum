use dioxus::prelude::*;
use shared_types::{NewTicket, Ticket, UpdateTicket};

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
fn validate_title(title: &str) -> Result<(), AppError> {
    let title = title.trim();

    if title.is_empty() {
        return Err(AppError::Validation("Title is required".to_string()));
    }

    if title.chars().count() > MAX_TITLE_LEN {
        return Err(AppError::Validation(format!(
            "Title cannot exceed {MAX_TITLE_LEN} characters"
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

    validate_title(&input.title)?;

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

#[cfg(feature = "server")]
fn parse_id(id: &str) -> Result<uuid::Uuid, AppError> {
    uuid::Uuid::parse_str(id).map_err(|_| AppError::NotFound("Ticket not found".to_string()))
}

#[cfg(feature = "server")]
async fn fetch_ticket(id: &str) -> Result<Ticket, AppError> {
    use crate::server::db;

    let id = parse_id(id)?;

    let row =
        sqlx::query_as::<_, TicketRow>("SELECT id, title, body, done FROM tickets WHERE id = $1")
            .bind(id)
            .fetch_optional(db::pool()?)
            .await?;

    row.map(Ticket::from)
        .ok_or_else(|| AppError::NotFound("Ticket not found".to_string()))
}

#[cfg(feature = "server")]
async fn update_ticket_row(id: &str, input: UpdateTicket) -> Result<Ticket, AppError> {
    use crate::server::db;

    validate_title(&input.title)?;

    let id = parse_id(id)?;

    let row = sqlx::query_as::<_, TicketRow>(
        "UPDATE tickets SET title = CASE WHEN $3 THEN title ELSE $2 END, body = CASE WHEN $3 THEN body ELSE $4 END, done = $3 WHERE id = $1 RETURNING id, title, body, done",
    )
    .bind(id)
    .bind(input.title.trim())
    .bind(input.done)
    .bind(&input.body)
    .fetch_optional(db::pool()?)
    .await?;

    row.map(Ticket::from)
        .ok_or_else(|| AppError::NotFound("Ticket not found".to_string()))
}

#[cfg(feature = "server")]
async fn delete_ticket_row(id: uuid::Uuid) -> Result<(), AppError> {
    use crate::server::db;

    let result = sqlx::query("DELETE FROM tickets WHERE id = $1")
        .bind(id)
        .execute(db::pool()?)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Ticket not found".to_string()));
    }

    Ok(())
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

#[post("/api/delete_ticket", cookies: CookieJar)]
pub async fn delete_ticket(id: uuid::Uuid) -> ServerFnResult<()> {
    require_session(&cookies).await?;

    Ok(delete_ticket_row(id).await?)
}

#[get("/api/get_ticket/{id}", cookies: CookieJar)]
pub async fn get_ticket(id: String) -> ServerFnResult<Ticket> {
    require_session(&cookies).await?;

    Ok(fetch_ticket(&id).await?)
}

#[post("/api/update_ticket", cookies: CookieJar)]
pub async fn update_ticket(id: String, input: UpdateTicket) -> ServerFnResult<Ticket> {
    require_session(&cookies).await?;

    Ok(update_ticket_row(&id, input).await?)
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
    async fn get_returns_the_created_ticket() {
        if setup().await.is_none() {
            return;
        }

        let created = insert_ticket(NewTicket {
            title: "fetch me".to_string(),
            body: "with details".to_string(),
        })
        .await
        .expect("create ticket");

        let fetched = fetch_ticket(&created.id.to_string())
            .await
            .expect("get ticket");

        assert_eq!(fetched, created);
    }

    #[tokio::test]
    async fn getting_a_missing_ticket_returns_not_found() {
        if setup().await.is_none() {
            return;
        }

        let error = fetch_ticket(&uuid::Uuid::now_v7().to_string())
            .await
            .expect_err("missing ticket should not load");

        assert!(matches!(error, AppError::NotFound(_)));
    }

    #[tokio::test]
    async fn getting_a_malformed_id_returns_not_found() {
        if setup().await.is_none() {
            return;
        }

        let error = fetch_ticket("not-a-uuid")
            .await
            .expect_err("malformed id should not load");

        assert!(matches!(error, AppError::NotFound(_)));
    }

    #[tokio::test]
    async fn update_changes_title_body_and_done() {
        if setup().await.is_none() {
            return;
        }

        let created = insert_ticket(NewTicket {
            title: "before".to_string(),
            body: "old body".to_string(),
        })
        .await
        .expect("create ticket");

        let updated = update_ticket_row(
            &created.id.to_string(),
            UpdateTicket {
                title: "after".to_string(),
                body: "new body".to_string(),
                done: false,
            },
        )
        .await
        .expect("update ticket");

        assert_eq!(updated.title, "after");
        assert_eq!(updated.body, "new body");
        assert!(!updated.done);
    }

    #[tokio::test]
    async fn update_with_done_true_keeps_title_and_body() {
        if setup().await.is_none() {
            return;
        }

        let created = insert_ticket(NewTicket {
            title: "finish me".to_string(),
            body: "frozen body".to_string(),
        })
        .await
        .expect("create ticket");

        let updated = update_ticket_row(
            &created.id.to_string(),
            UpdateTicket {
                title: "finished".to_string(),
                body: "ignored body".to_string(),
                done: true,
            },
        )
        .await
        .expect("update ticket");

        assert_eq!(updated.title, "finish me");
        assert_eq!(updated.body, "frozen body");
        assert!(updated.done);
    }

    #[tokio::test]
    async fn update_with_blank_title_is_rejected() {
        if setup().await.is_none() {
            return;
        }

        let created = insert_ticket(NewTicket {
            title: "keep title".to_string(),
            body: String::new(),
        })
        .await
        .expect("create ticket");

        let error = update_ticket_row(
            &created.id.to_string(),
            UpdateTicket {
                title: "   ".to_string(),
                body: String::new(),
                done: false,
            },
        )
        .await
        .expect_err("validation should fail");

        assert!(matches!(error, AppError::Validation(_)));
    }

    #[tokio::test]
    async fn updating_a_missing_ticket_returns_not_found() {
        if setup().await.is_none() {
            return;
        }

        let error = update_ticket_row(
            &uuid::Uuid::now_v7().to_string(),
            UpdateTicket {
                title: "ghost".to_string(),
                body: String::new(),
                done: false,
            },
        )
        .await
        .expect_err("missing ticket should not update");

        assert!(matches!(error, AppError::NotFound(_)));
    }

    #[tokio::test]
    async fn delete_removes_the_ticket() {
        if setup().await.is_none() {
            return;
        }

        let created = insert_ticket(NewTicket {
            title: "delete me".to_string(),
            body: String::new(),
        })
        .await
        .expect("create ticket");

        delete_ticket_row(created.id).await.expect("delete ticket");

        let all = fetch_tickets().await.expect("list tickets");

        assert!(!all.iter().any(|ticket| ticket.id == created.id));
    }

    #[tokio::test]
    async fn deleting_a_missing_ticket_returns_not_found() {
        if setup().await.is_none() {
            return;
        }

        let error = delete_ticket_row(uuid::Uuid::now_v7())
            .await
            .expect_err("missing ticket should not delete");

        assert!(matches!(error, AppError::NotFound(_)));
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
            title: "ticket without session".to_string(),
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

        let delete_error = delete_ticket(uuid::Uuid::now_v7())
            .await
            .expect_err("delete_ticket must require a session");

        assert_eq!(
            crate::api_error::api_error(&delete_error).code,
            ApiErrorCode::Unauthorized
        );

        let get_error = get_ticket(uuid::Uuid::now_v7().to_string())
            .await
            .expect_err("get_ticket must require a session");

        assert_eq!(
            crate::api_error::api_error(&get_error).code,
            ApiErrorCode::Unauthorized
        );

        let update_error = update_ticket(
            uuid::Uuid::now_v7().to_string(),
            UpdateTicket {
                title: "ticket without session".to_string(),
                body: String::new(),
                done: false,
            },
        )
        .await
        .expect_err("update_ticket must require a session");

        assert_eq!(
            crate::api_error::api_error(&update_error).code,
            ApiErrorCode::Unauthorized
        );
    }
}
