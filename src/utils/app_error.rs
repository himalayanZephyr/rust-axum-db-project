use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use jsonwebtoken::errors;
use serde_json::json;

pub enum AppError {
    BadRequest,
    DbError,
    ResourceNotFound,
    InternalServerError,
    Unauthorized,
}

pub struct AppErrorResponse {
    error: AppError,
    message: String,
}

impl AppErrorResponse {
    pub fn new(err: AppError, msg: impl Into<String>) -> Self {
        Self {
            error: err,
            message: msg.into(),
        }
    }
}

impl IntoResponse for AppErrorResponse {
    fn into_response(self) -> Response {
        let (status, message) = match self.error {
            AppError::BadRequest => (
                StatusCode::BAD_REQUEST,
                format!("Bad Request: {}", self.message),
            ),
            AppError::DbError => (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Db encountered error: {}", self.message),
            ),
            AppError::ResourceNotFound => (
                StatusCode::NOT_FOUND,
                format!("Resource not found: {}", self.message),
            ),
            AppError::InternalServerError => (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Internal Server Error encountered: {}", self.message),
            ),
            AppError::Unauthorized => (
                StatusCode::UNAUTHORIZED,
                format!("Not authorized: {}", self.message),
            ),
        };

        (
            status,
            Json(json!({
                "error": message
            })),
        )
            .into_response()
    }
}

impl From<errors::Error> for AppErrorResponse {
    fn from(value: errors::Error) -> Self {
        let (error, message) = match value.kind() {
            errors::ErrorKind::InvalidToken
            | errors::ErrorKind::InvalidSignature
            | errors::ErrorKind::ExpiredSignature => (AppError::Unauthorized, "Not authorized"),
            _ => (
                AppError::InternalServerError,
                "Encountered internal server error",
            ),
        };

        AppErrorResponse {
            error,
            message: message.to_string(),
        }
    }
}
