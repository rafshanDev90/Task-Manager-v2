//! HTTP error mapping for the API layer.
//!
//! Repository and extractor errors are converted into [`AppError`], which
//! renders a consistent JSON body with an appropriate status code.

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

use crate::domain::TaskRepoError;

/// Errors that can be returned from an HTTP handler.
#[derive(Debug)]
pub enum AppError {
    NotFound,
    InvalidInput(String),
    Conflict(String),
    Internal(String),
}

impl AppError {
    fn status(&self) -> StatusCode {
        match self {
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::InvalidInput(_) => StatusCode::BAD_REQUEST,
            Self::Conflict(_) => StatusCode::CONFLICT,
            Self::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn code(&self) -> &'static str {
        match self {
            Self::NotFound => "not_found",
            Self::InvalidInput(_) => "invalid_input",
            Self::Conflict(_) => "conflict",
            Self::Internal(_) => "internal",
        }
    }

    /// Message returned to the client. Internal details are logged but never
    /// exposed.
    fn public_message(&self) -> String {
        match self {
            Self::NotFound => "task not found".to_owned(),
            Self::InvalidInput(message) | Self::Conflict(message) => message.clone(),
            Self::Internal(detail) => {
                tracing::error!(error = %detail, "internal server error");
                "internal server error".to_owned()
            }
        }
    }
}

#[derive(Debug, Serialize)]
struct ErrorBody {
    error: &'static str,
    message: String,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = self.status();
        let body = ErrorBody {
            error: self.code(),
            message: self.public_message(),
        };

        (status, Json(body)).into_response()
    }
}

impl From<TaskRepoError> for AppError {
    fn from(error: TaskRepoError) -> Self {
        match error {
            TaskRepoError::NotFound => Self::NotFound,
            TaskRepoError::InvalidInput(message) => Self::InvalidInput(message),
            TaskRepoError::Conflict(message) => Self::Conflict(message),
            TaskRepoError::Internal(message) => Self::Internal(message),
        }
    }
}

impl From<JsonRejection> for AppError {
    fn from(rejection: JsonRejection) -> Self {
        Self::InvalidInput(rejection.body_text())
    }
}

impl From<PathRejection> for AppError {
    fn from(rejection: PathRejection) -> Self {
        Self::InvalidInput(rejection.body_text())
    }
}

impl From<QueryRejection> for AppError {
    fn from(rejection: QueryRejection) -> Self {
        Self::InvalidInput(rejection.body_text())
    }
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotFound => write!(f, "task not found"),
            Self::InvalidInput(message) => write!(f, "invalid input: {message}"),
            Self::Conflict(message) => write!(f, "conflict: {message}"),
            Self::Internal(message) => write!(f, "internal error: {message}"),
        }
    }
}

impl std::error::Error for AppError {}
