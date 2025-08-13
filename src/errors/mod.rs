use axum::{Json, http::StatusCode, response::IntoResponse};
use thiserror::Error;

use crate::utils::response::ApiResponse;

/// Custom error type for the application.
///
/// This enum centralizes all possible errors that can occur within the application,
#[derive(Error, Debug)]
pub enum Error {
    /// An error that occurs during server initialization, for example,
    /// when the server fails to bind to an address.
    #[error("Failed to initialize the server: {0}")]
    InitializationError(#[from] std::io::Error),

    #[error("Password hashing failed: {0}")]
    PasswordHashingError(String),
}

impl IntoResponse for Error {
    fn into_response(self) -> axum::response::Response {
        let (status_code, error_message) = match self {
            Error::InitializationError(ref e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
            Error::PasswordHashingError(e) => (StatusCode::INTERNAL_SERVER_ERROR, e),
        };

        let api_response = ApiResponse::error_with_code(status_code.into(), error_message);
        (status_code, Json(api_response)).into_response()
    }
}

/// Custom `Result` type for the application.
pub type Result<T> = std::result::Result<T, Error>;
