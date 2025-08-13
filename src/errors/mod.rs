use axum::{Json, http::StatusCode, response::IntoResponse};
use thiserror::Error;

use crate::{
    errors::{auth::AuthError, repository::RepositoryError},
    utils::response::ApiResponse,
};

pub mod auth;
pub mod repository;

/// Custom error type for the application.
///
/// This enum centralizes all possible errors that can occur within the application,
#[derive(Error, Debug)]
pub enum Error {
    /// An error that occurs during server initialization, for example,
    /// when the server fails to bind to an address.
    #[error("Failed to initialize the server: {0}")]
    InitializationError(#[from] std::io::Error),

    #[error("Failed to initialize the database: {0}")]
    DatabaseInitialization(#[from] sqlx::Error),

    #[error("Password hashing failed: {0}")]
    PasswordHashingError(String),

    #[error("Authentication Error: {0}")]
    Auth(#[from] AuthError),

    #[error("Failed to read enviroments variables: {0}")]
    Env(#[from] std::env::VarError),

    #[error("Repository error: {0}")]
    Repository(#[from] RepositoryError),
}

impl IntoResponse for Error {
    fn into_response(self) -> axum::response::Response {
        let (status_code, error_message) = match self {
            Error::InitializationError(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
            Error::DatabaseInitialization(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
            Error::PasswordHashingError(e) => (StatusCode::INTERNAL_SERVER_ERROR, e),
            Error::Env(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
            Error::Auth(auth_err) => match auth_err {
                AuthError::InvalidCredentials => {
                    (StatusCode::UNAUTHORIZED, "Invalid credentials".to_string())
                }
                AuthError::TokenExpired => {
                    (StatusCode::UNAUTHORIZED, "Token has expired".to_string())
                }
                AuthError::InvalidTokenType => {
                    (StatusCode::UNAUTHORIZED, "Invalid token type".to_string())
                }
                AuthError::MissingToken => (
                    StatusCode::UNAUTHORIZED,
                    "Authentication token required".to_string(),
                ),
                AuthError::JwtTokenError(_) => {
                    (StatusCode::UNAUTHORIZED, "Authentication error".to_string())
                }
            },
            Error::Repository(repo_err) => match repo_err {
                RepositoryError::NotFound => {
                    (StatusCode::NOT_FOUND, "Resource not found".to_string())
                }
                RepositoryError::UniqueViolation(msg) => (StatusCode::CONFLICT, msg),
                RepositoryError::ForeignKeyViolation(msg) => (StatusCode::BAD_REQUEST, msg),
                _ => (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Repository error occurred".to_string(),
                ),
            },
        };

        let api_response = ApiResponse::error_with_code(status_code.into(), error_message);
        (status_code, Json(api_response)).into_response()
    }
}

/// Custom `Result` type for the application.
pub type Result<T> = std::result::Result<T, Error>;
