//! Types shared between the server and the client.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A ticket as stored on the server and rendered on the client.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ticket {
    pub id: Uuid,
    pub title: String,
    pub body: String,
    pub done: bool,
}

/// Payload sent by the client to create a ticket.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewTicket {
    pub title: String,
    pub body: String,
}

/// Payload sent by the client to update a ticket.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateTicket {
    pub title: String,
    pub body: String,
    pub done: bool,
}

/// Machine-readable error kind returned by the server.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApiErrorCode {
    Validation,
    Unauthorized,
    NotFound,
    Internal,
}

/// The authenticated user exposed to the UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthUser {
    pub email: String,
    pub name: String,
}

/// Error payload shared by server and client.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApiError {
    pub code: ApiErrorCode,
    pub message: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticket_roundtrips_through_json() {
        let ticket = Ticket {
            id: Uuid::now_v7(),
            title: "Write the talk".to_string(),
            body: "45 minutes".to_string(),
            done: false,
        };

        let json = serde_json::to_string(&ticket).expect("serialize");
        let decoded: Ticket = serde_json::from_str(&json).expect("deserialize");

        assert_eq!(ticket, decoded);
    }

    #[test]
    fn api_error_roundtrips_through_json() {
        let error = ApiError {
            code: ApiErrorCode::Validation,
            message: "Title is required".to_string(),
        };

        let json = serde_json::to_string(&error).expect("serialize");
        let decoded: ApiError = serde_json::from_str(&json).expect("deserialize");

        assert_eq!(error, decoded);
        assert!(json.contains("validation"), "json: {json}");
    }

    #[test]
    fn new_ticket_roundtrips_through_json() {
        let new_ticket = NewTicket {
            title: "Scaffold".to_string(),
            body: "workspace".to_string(),
        };

        let json = serde_json::to_string(&new_ticket).expect("serialize");
        let decoded: NewTicket = serde_json::from_str(&json).expect("deserialize");

        assert_eq!(new_ticket, decoded);
    }

    #[test]
    fn update_ticket_roundtrips_through_json() {
        let update = UpdateTicket {
            title: "Updated".to_string(),
            body: "New body".to_string(),
            done: true,
        };

        let json = serde_json::to_string(&update).expect("serialize");
        let decoded: UpdateTicket = serde_json::from_str(&json).expect("deserialize");

        assert_eq!(update, decoded);
    }

    #[test]
    fn auth_user_roundtrips_through_json() {
        let user = AuthUser {
            email: "user@localhost".to_string(),
            name: "user".to_string(),
        };

        let json = serde_json::to_string(&user).expect("serialize");
        let decoded: AuthUser = serde_json::from_str(&json).expect("deserialize");

        assert_eq!(user, decoded);
    }

    #[test]
    fn unauthorized_error_code_serializes_snake_case() {
        let json = serde_json::to_string(&ApiErrorCode::Unauthorized).expect("serialize");

        assert_eq!(json, "\"unauthorized\"");
    }
}
