use crate::errors::{Result, auth::AuthError};
use chrono::{Duration, Utc};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum JwtError {
    #[error("Token error: {0}")]
    TokenError(#[from] jsonwebtoken::errors::Error),

    #[error("Invalid token type")]
    InvalidType,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum TokenType {
    Access,
    Refresh,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub exp: i64,
    pub iat: i64,
    pub jti: String,
    pub token_type: TokenType,
    #[serde(default)]
    pub roles: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct TokenPair {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: i64,
}

pub struct JwtManager {
    secret: String,
    access_duration: Duration,
    refresh_duration: Duration,
}

impl JwtManager {
    pub fn new(secret: String) -> Self {
        Self {
            secret,
            access_duration: Duration::minutes(15),
            refresh_duration: Duration::days(7),
        }
    }

    pub fn with_durations(secret: String, access_minutes: i64, refresh_days: i64) -> Self {
        Self {
            secret,
            access_duration: Duration::minutes(access_minutes),
            refresh_duration: Duration::days(refresh_days),
        }
    }

    /// Generate access and refresh token pair
    pub fn generate_tokens(&self, user_id: &str, roles: Vec<String>) -> Result<TokenPair> {
        let access_token = self.create_token(user_id, TokenType::Access, roles.clone())?;
        let refresh_token = self.create_token(user_id, TokenType::Refresh, roles)?;

        Ok(TokenPair {
            access_token,
            refresh_token,
            expires_in: self.access_duration.num_seconds(),
        })
    }

    fn create_token(
        &self,
        user_id: &str,
        token_type: TokenType,
        roles: Vec<String>,
    ) -> Result<String> {
        let now = Utc::now();
        let duration = match token_type {
            TokenType::Access => self.access_duration,
            TokenType::Refresh => self.refresh_duration,
        };

        let claims = Claims {
            sub: user_id.to_string(),
            exp: (now + duration).timestamp(),
            iat: now.timestamp(),
            jti: Uuid::new_v4().to_string(),
            token_type,
            roles,
        };

        let header = Header::new(Algorithm::HS256);
        let key = EncodingKey::from_secret(self.secret.as_bytes());

        let token = encode(&header, &claims, &key).map_err(AuthError::from)?;
        Ok(token)
    }

    pub fn validate_token(&self, token: &str) -> Result<Claims> {
        let key = DecodingKey::from_secret(self.secret.as_bytes());
        let validation = Validation::new(Algorithm::HS256);

        let token_data = decode::<Claims>(token, &key, &validation).map_err(AuthError::from)?;

        Ok(token_data.claims)
    }

    pub fn validate_access_token(&self, token: &str) -> Result<Claims> {
        let claims = self.validate_token(token)?;
        if claims.token_type != TokenType::Access {
            return Err(AuthError::InvalidTokenType.into());
        }

        Ok(claims)
    }

    pub fn validate_refresh_token(&self, token: &str) -> Result<Claims> {
        let claims = self.validate_token(token)?;
        if claims.token_type != TokenType::Refresh {
            return Err(AuthError::InvalidTokenType.into());
        }

        Ok(claims)
    }

    pub fn refresh_access_token(&self, refresh_token: &str) -> Result<String> {
        let claims = self.validate_refresh_token(refresh_token)?;
        self.create_token(&claims.sub, TokenType::Access, claims.roles)
    }

    pub fn get_user_id(&self, token: &str) -> Option<String> {
        let key = DecodingKey::from_secret(self.secret.as_bytes());
        let mut validation = Validation::new(Algorithm::HS256);
        validation.validate_exp = false;

        decode::<Claims>(token, &key, &validation)
            .ok()
            .map(|data| data.claims.sub)
    }
}

/// Helper to extract Bearer token from Authorization header
pub fn extract_bearer_token(auth_header: &str) -> Option<&str> {
    auth_header.strip_prefix("Bearer ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_token_generation_and_validation() {
        let jwt = JwtManager::new("test-secret-key".to_string());

        let tokens = jwt
            .generate_tokens("user123", vec!["admin".to_string()])
            .unwrap();

        // Validate access token
        let claims = jwt.validate_access_token(&tokens.access_token).unwrap();
        assert_eq!(claims.sub, "user123");
        assert_eq!(claims.token_type, TokenType::Access);
        assert!(claims.roles.contains(&"admin".to_string()));

        // Validate refresh token
        let refresh_claims = jwt.validate_refresh_token(&tokens.refresh_token).unwrap();
        assert_eq!(refresh_claims.sub, "user123");
        assert_eq!(refresh_claims.token_type, TokenType::Refresh);
    }

    #[test]
    fn test_token_refresh() {
        let jwt = JwtManager::new("test-secret-key".to_string());

        let tokens = jwt.generate_tokens("user123", vec![]).unwrap();
        let new_access_token = jwt.refresh_access_token(&tokens.refresh_token).unwrap();

        let claims = jwt.validate_access_token(&new_access_token).unwrap();
        assert_eq!(claims.sub, "user123");
    }

    #[test]
    fn test_bearer_extraction() {
        assert_eq!(extract_bearer_token("Bearer abc123"), Some("abc123"));
        assert_eq!(extract_bearer_token("Basic abc123"), None);
        assert_eq!(extract_bearer_token("Bearer "), Some(""));
    }
}
