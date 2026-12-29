use actix_web::{HttpResponse, ResponseError, http::StatusCode};
use serde::Serialize;
use serde_json::json;
use thiserror::Error;

#[derive(Debug, Error)]
#[allow(dead_code)]
pub enum DomainError {
    #[error("validation error: {0}")]
    Validation(String),
    #[error("user not found: {0}")]
    UserNotFound(u64),
    #[error("user already exists: {0}")]
    UserAlreadyExists(u64),
    #[error("post not found: {0}")]
    PostNotFound(u64),
    #[error("invalid credentials for user {0}")]
    InvalidCredentials(String),
    #[error("forbidden for user: {0}")]
    Forbidden(String),
    #[error("internal server error: {0}")]
    Internal(String),
}

#[derive(Debug, Error)]
pub enum BlogError {
    #[error("validation error: {0}")]
    Validation(String),
    #[error("not found: {0}")]
    NotFound(String),
    #[error("already exists: {0}")]
    AlreadyExists(u64),
    #[error("unauthorized: {0}")]
    Unauthorized(String),
    #[error("forbidden for user: {0}")]
    Forbidden(String),
    #[error("internal server error: {0}")]
    Internal(String),
}

#[derive(Serialize)]
struct ErrorBody<'a> {
    error: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    details: Option<serde_json::Value>,
}

impl ResponseError for BlogError {
    fn status_code(&self) -> StatusCode {
        match self {
            BlogError::Validation(_) => StatusCode::BAD_REQUEST,
            BlogError::NotFound(_) => StatusCode::NOT_FOUND,
            BlogError::AlreadyExists(_) => StatusCode::BAD_REQUEST,
            BlogError::Unauthorized(_) => StatusCode::UNAUTHORIZED,
            BlogError::Forbidden(_) => StatusCode::FORBIDDEN,
            BlogError::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn error_response(&self) -> HttpResponse {
        let message = self.to_string();
        let details = match self {
            BlogError::Validation(msg) => Some(json!({ "message": msg })),
            BlogError::NotFound(resource) => Some(json!({ "resource": resource })),
            BlogError::AlreadyExists(user) => Some(json!({ "user": user })),
            BlogError::Unauthorized(user) => Some(json!({ "user": user })),
            BlogError::Forbidden(user) => Some(json!({ "user": user })),
            BlogError::Internal(_) => None,
        };
        let body = ErrorBody {
            error: &message,
            details,
        };
        HttpResponse::build(self.status_code()).json(body)
    }
}

impl From<DomainError> for BlogError {
    fn from(value: DomainError) -> Self {
        match value {
            DomainError::Validation(msg) => BlogError::Validation(msg),
            DomainError::UserNotFound(id) => BlogError::NotFound(format!("user {}", id)),
            DomainError::PostNotFound(id) => BlogError::NotFound(format!("post {}", id)),
            DomainError::InvalidCredentials(msg) => BlogError::Unauthorized(msg),
            DomainError::Forbidden(user) => BlogError::Forbidden(user),
            DomainError::UserAlreadyExists(id) => BlogError::AlreadyExists(id),
            DomainError::Internal(msg) => BlogError::Internal(msg),
        }
    }
}
