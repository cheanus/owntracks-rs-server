use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;

#[derive(Debug)]
pub enum AppError {
    Unauthorized,
    InvalidJson(String),
    MissingFields(String),
    DbError(String),
    InvalidParams(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code, message) = match self {
            AppError::Unauthorized => (
                StatusCode::UNAUTHORIZED,
                "UNAUTHORIZED",
                "Invalid credentials",
            ),
            AppError::InvalidJson(ref msg) => {
                (StatusCode::BAD_REQUEST, "INVALID_JSON", msg.as_str())
            }
            AppError::MissingFields(ref msg) => {
                (StatusCode::BAD_REQUEST, "MISSING_FIELDS", msg.as_str())
            }
            AppError::DbError(ref msg) => {
                (StatusCode::INTERNAL_SERVER_ERROR, "DB_ERROR", msg.as_str())
            }
            AppError::InvalidParams(ref msg) => {
                (StatusCode::BAD_REQUEST, "INVALID_PARAMS", msg.as_str())
            }
        };

        let body = json!({
            "error": message,
            "code": code,
        });

        (status, Json(body)).into_response()
    }
}

impl From<sqlx::Error> for AppError {
    fn from(e: sqlx::Error) -> Self {
        AppError::DbError(e.to_string())
    }
}

impl From<serde_json::Error> for AppError {
    fn from(e: serde_json::Error) -> Self {
        AppError::InvalidJson(e.to_string())
    }
}
