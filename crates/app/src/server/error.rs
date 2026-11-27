use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use dioxus::prelude::ServerFnError;
use shared_types::{ApiError, ApiErrorCode};
use thiserror::Error;

/// Errors raised by server-side code.
#[derive(Debug, Error)]
pub enum AppError {
    #[error("{0}")]
    Validation(String),
    #[error("{0}")]
    Unauthorized(String),
    #[error("{0}")]
    NotFound(String),
    #[error("auth error: {0}")]
    Auth(String),
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

impl AppError {
    pub fn status(&self) -> StatusCode {
        match self {
            Self::Validation(_) => StatusCode::UNPROCESSABLE_ENTITY,
            Self::Unauthorized(_) => StatusCode::UNAUTHORIZED,
            Self::NotFound(_) => StatusCode::NOT_FOUND,
            Self::Auth(_) => StatusCode::BAD_GATEWAY,
            Self::Database(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    /// The payload sent to the client. Internal details never leave the server.
    pub fn api_error(&self) -> ApiError {
        match self {
            Self::Validation(message) => ApiError {
                code: ApiErrorCode::Validation,
                message: message.clone(),
            },
            Self::Unauthorized(message) => ApiError {
                code: ApiErrorCode::Unauthorized,
                message: message.clone(),
            },
            Self::NotFound(message) => ApiError {
                code: ApiErrorCode::NotFound,
                message: message.clone(),
            },
            Self::Auth(error) => {
                tracing::error!(%error, "authentication error");

                ApiError {
                    code: ApiErrorCode::Internal,
                    message: "Authentication error".to_string(),
                }
            }
            Self::Database(error) => {
                tracing::error!(%error, "database error");

                ApiError {
                    code: ApiErrorCode::Internal,
                    message: "Internal error".to_string(),
                }
            }
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        (self.status(), Json(self.api_error())).into_response()
    }
}

impl From<AppError> for ServerFnError {
    fn from(error: AppError) -> Self {
        let api_error = error.api_error();
        let details = serde_json::to_value(&api_error).ok();

        ServerFnError::ServerError {
            message: api_error.message,
            code: error.status().as_u16(),
            details,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validation_maps_to_422_with_its_message() {
        let error = AppError::Validation("Title is required".to_string());

        assert_eq!(error.status(), StatusCode::UNPROCESSABLE_ENTITY);

        let api_error = error.api_error();
        assert_eq!(api_error.code, ApiErrorCode::Validation);
        assert_eq!(api_error.message, "Title is required");
    }

    #[test]
    fn not_found_maps_to_404() {
        let error = AppError::NotFound("Ticket not found".to_string());

        assert_eq!(error.status(), StatusCode::NOT_FOUND);
        assert_eq!(error.api_error().code, ApiErrorCode::NotFound);
    }

    #[test]
    fn unauthorized_maps_to_401_with_its_message() {
        let error = AppError::Unauthorized("missing session".to_string());

        assert_eq!(error.status(), StatusCode::UNAUTHORIZED);

        let api_error = error.api_error();
        assert_eq!(api_error.code, ApiErrorCode::Unauthorized);
        assert_eq!(api_error.message, "missing session");
    }

    #[test]
    fn auth_errors_do_not_leak_details() {
        let error = AppError::Auth("OIDC discovery failed".to_string());

        assert_eq!(error.status(), StatusCode::BAD_GATEWAY);

        let api_error = error.api_error();
        assert_eq!(api_error.code, ApiErrorCode::Internal);
        assert_eq!(api_error.message, "Authentication error");
    }

    #[test]
    fn database_errors_do_not_leak_details() {
        let error = AppError::Database(sqlx::Error::PoolClosed);

        assert_eq!(error.status(), StatusCode::INTERNAL_SERVER_ERROR);

        let api_error = error.api_error();
        assert_eq!(api_error.code, ApiErrorCode::Internal);
        assert_eq!(api_error.message, "Internal error");
    }

    #[test]
    fn server_fn_error_carries_the_typed_payload() {
        let error: ServerFnError = AppError::Validation("Title too long".to_string()).into();

        let ServerFnError::ServerError { code, details, .. } = error else {
            panic!("expected a server error");
        };

        assert_eq!(code, 422);

        let details = details.expect("details are present");
        let api_error: ApiError = serde_json::from_value(details).expect("decode details");

        assert_eq!(api_error.code, ApiErrorCode::Validation);
        assert_eq!(api_error.message, "Title too long");
    }
}
