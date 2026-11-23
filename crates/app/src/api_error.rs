use dioxus::prelude::ServerFnError;
use shared_types::{ApiError, ApiErrorCode};

/// Recovers the typed payload carried by a server function error.
pub fn api_error(error: &ServerFnError) -> ApiError {
    if let ServerFnError::ServerError {
        message, details, ..
    } = error
    {
        if let Some(details) = details {
            if let Ok(api_error) = serde_json::from_value::<ApiError>(details.clone()) {
                return api_error;
            }
        }

        return ApiError {
            code: ApiErrorCode::Internal,
            message: message.clone(),
        };
    }

    ApiError {
        code: ApiErrorCode::Internal,
        message: error.to_string(),
    }
}
