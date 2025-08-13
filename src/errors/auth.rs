use thiserror::Error;

#[derive(Error, Debug)]
pub enum AuthError {
    #[error("Invalid credentials")]
    InvalidCredentials,

    #[error("Token expired")]
    TokenExpired,

    #[error("Invalid token type")]
    InvalidTokenType,

    #[error("Missing token")]
    MissingToken,

    #[error("Jwt token error: {0}")]
    JwtTokenError(#[from] jsonwebtoken::errors::Error),
}

