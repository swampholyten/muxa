use super::model::*;
use super::traits::*;
use crate::errors::repository::RepositoryError;
use crate::{
    errors::Result,
    modules::user::dto::{CreateUserDto, UpdateUserDto},
};
use async_trait::async_trait;
use std::sync::Arc;
use uuid::Uuid;
use validator::Validate;

pub struct UserService {
    repository: Arc<dyn UserRepositoryTrait>,
}

impl UserService {
    pub fn new(repository: Arc<dyn UserRepositoryTrait>) -> Self {
        Self { repository }
    }

    fn validate_create_dto(&self, dto: &CreateUserDto) -> Result<()> {
        dto.validate().map_err(RepositoryError::Validation)?;

        Ok(())
    }

    fn validate_update_dto(&self, dto: &UpdateUserDto) -> Result<()> {
        dto.validate().map_err(RepositoryError::Validation)?;

        Ok(())
    }
}

#[async_trait]
impl UserServiceTrait for UserService {
    async fn create_user(&self, request: CreateUserDto) -> Result<User> {
        // Validate the request
        self.validate_create_dto(&request)?;

        // Check if user with email already exists
        if let Some(_existing_user) = self.repository.find_by_email(&request.email).await? {
            return Err(RepositoryError::Database(
                "User with this email already exists".to_string(),
            )
            .into());
        }

        self.repository.create(request).await
    }

    async fn get_user_by_id(&self, id: Uuid) -> Result<Option<User>> {
        self.repository.find_by_id(id).await
    }

    async fn get_user_by_email(&self, email: &str) -> Result<Option<User>> {
        self.repository.find_by_email(email).await
    }

    async fn list_users(&self, limit: Option<i32>, offset: Option<i32>) -> Result<Vec<User>> {
        let limit = match limit {
            Some(l) if l > 100 => Some(100), // Max 100 items per page
            Some(l) if l < 1 => Some(10),    // Min 10 items per page
            other => other,
        };

        let offset = match offset {
            Some(o) if o < 0 => Some(0), // Offset cannot be negative
            other => other,
        };

        self.repository.list(limit, offset).await
    }

    async fn update_user(&self, id: Uuid, update: UpdateUserDto) -> Result<User> {
        self.validate_update_dto(&update)?;

        if self.repository.find_by_id(id).await?.is_none() {
            return Err(RepositoryError::NotFound(format!("User with id {id} not found")).into());
        }

        // Check if email is already taken by another user (if email is being updated)
        if let Some(ref email) = update.email
            && let Some(existing_user) = self.repository.find_by_email(email).await?
            && existing_user.id != id
        {
            return Err(RepositoryError::Database("Email already taken".to_string()).into());
        }

        self.repository.update(id, update).await
    }

    async fn delete_user(&self, id: Uuid) -> Result<()> {
        // Check if user exists first
        if self.repository.find_by_id(id).await?.is_none() {
            return Err(RepositoryError::NotFound(format!("User with id {id} not found")).into());
        }

        self.repository.delete(id).await
    }

    async fn count_users(&self) -> Result<i64> {
        self.repository.count().await
    }
}
