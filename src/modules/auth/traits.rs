use super::dto::*;
use super::model::*;
use crate::errors::Result;
use async_trait::async_trait;
use uuid::Uuid;

#[async_trait]
pub trait AuthRepositoryTrait: Send + Sync {
    async fn create_credentials(
        &self,
        user_id: Uuid,
        password_hash: &str,
    ) -> Result<AuthCredentials>;
    async fn find_by_user_id(&self, user_id: Uuid) -> Result<Option<AuthCredentials>>;
    async fn update_password_hash(&self, user_id: Uuid, new_password_hash: &str) -> Result<()>;
    async fn delete_by_user_id(&self, user_id: Uuid) -> Result<()>;
}

#[async_trait]
pub trait AuthServiceTrait: Send + Sync {
    async fn register(&self, request: RegisterDto) -> Result<AuthResponse>;
    async fn login(&self, request: LoginDto) -> Result<AuthResponse>;
    async fn refresh_token(&self, refresh_token: &str) -> Result<crate::utils::jwt::TokenPair>;
    async fn change_password(&self, user_id: Uuid, request: ChangePasswordDto) -> Result<()>;
    async fn verify_user_password(&self, user_id: Uuid, password: &str) -> Result<bool>;
}
