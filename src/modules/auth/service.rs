use super::{dto::*, model::*, traits::*};
use crate::{
    errors::{Result, auth::AuthError, repository::RepositoryError},
    modules::user::{dto::CreateUserDto, traits::UserServiceTrait},
    utils::{
        hash::{hash_password, verify_password},
        jwt::JwtManager,
    },
};
use async_trait::async_trait;
use std::sync::Arc;
use uuid::Uuid;
use validator::Validate;

pub struct AuthService {
    auth_repository: Arc<dyn AuthRepositoryTrait>,
    user_service: Arc<dyn UserServiceTrait>,
    jwt_manager: Arc<JwtManager>,
}

impl AuthService {
    pub fn new(
        auth_repository: Arc<dyn AuthRepositoryTrait>,
        user_service: Arc<dyn UserServiceTrait>,
        jwt_manager: Arc<JwtManager>,
    ) -> Self {
        Self {
            auth_repository,
            user_service,
            jwt_manager,
        }
    }
}

#[async_trait]
impl AuthServiceTrait for AuthService {
    async fn register(&self, request: RegisterDto) -> Result<AuthResponse> {
        // Validate request
        request.validate().map_err(RepositoryError::Validation)?;

        // Create user
        let create_user_dto = CreateUserDto {
            email: request.email.clone(),
            name: request.name.clone(),
        };

        let user = self.user_service.create_user(create_user_dto).await?;

        // Hash password
        let password_hash = hash_password(&request.password)?;

        // Create credentials
        let _credentials = self
            .auth_repository
            .create_credentials(user.id, &password_hash)
            .await?;

        // Generate tokens
        let tokens = self.jwt_manager.generate_tokens(&user.id.to_string())?;

        Ok(AuthResponse { user, tokens })
    }

    async fn login(&self, request: LoginDto) -> Result<AuthResponse> {
        // Validate request
        request.validate().map_err(RepositoryError::Validation)?;

        // Find user by email
        let user = self
            .user_service
            .get_user_by_email(&request.email)
            .await?
            .ok_or(AuthError::InvalidCredentials)?;

        // Get user credentials
        let credentials = self
            .auth_repository
            .find_by_user_id(user.id)
            .await?
            .ok_or(AuthError::InvalidCredentials)?;

        // Verify password
        if !verify_password(&request.password, &credentials.password_hash) {
            return Err(AuthError::InvalidCredentials.into());
        }

        // Generate tokens
        let tokens = self.jwt_manager.generate_tokens(&user.id.to_string())?;

        Ok(AuthResponse { user, tokens })
    }

    async fn refresh_token(&self, refresh_token: &str) -> Result<crate::utils::jwt::TokenPair> {
        // Validate refresh token and generate new access token
        let _new_access_token = self.jwt_manager.refresh_access_token(refresh_token)?;

        // Get user ID from refresh token to generate a new token pair
        let claims = self.jwt_manager.validate_refresh_token(refresh_token)?;

        // Generate new token pair
        let tokens = self.jwt_manager.generate_tokens(&claims.sub)?;

        Ok(tokens)
    }

    async fn change_password(&self, user_id: Uuid, request: ChangePasswordDto) -> Result<()> {
        // Validate request
        request.validate().map_err(RepositoryError::Validation)?;

        // Get current credentials
        let credentials = self
            .auth_repository
            .find_by_user_id(user_id)
            .await?
            .ok_or(AuthError::InvalidCredentials)?;

        // Verify current password
        if !verify_password(&request.current_password, &credentials.password_hash) {
            return Err(AuthError::InvalidCredentials.into());
        }

        // Hash new password
        let new_password_hash = hash_password(&request.new_password)?;

        // Update password
        self.auth_repository
            .update_password_hash(user_id, &new_password_hash)
            .await?;

        Ok(())
    }

    async fn verify_user_password(&self, user_id: Uuid, password: &str) -> Result<bool> {
        let credentials = self
            .auth_repository
            .find_by_user_id(user_id)
            .await?
            .ok_or(AuthError::InvalidCredentials)?;

        let valid = verify_password(password, &credentials.password_hash);
        Ok(valid)
    }
}
