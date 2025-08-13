use crate::{
    errors::Result,
    modules::user::dto::{CreateUserDto, UpdateUserDto},
};
use async_trait::async_trait;

use uuid::Uuid;

use super::model::*;

#[async_trait]
pub trait UserRepositoryTrait: Send + Sync {
    async fn create(&self, user: CreateUserDto) -> Result<User>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<User>>;
    async fn find_by_email(&self, email: &str) -> Result<Option<User>>;
    async fn find_by_username(&self, username: &str) -> Result<Option<User>>;
    async fn update(&self, id: Uuid, update: UpdateUserDto) -> Result<User>;
    async fn delete(&self, id: Uuid) -> Result<()>;
    async fn list(&self, limit: Option<i32>, offset: Option<i32>) -> Result<Vec<User>>;
    async fn count(&self) -> Result<i64>;
}

#[async_trait]
pub trait UserServiceTrait: Send + Sync {
    async fn create_user(&self, request: CreateUserDto) -> Result<User>;
    async fn get_user_by_id(&self, id: Uuid) -> Result<Option<User>>;
    async fn get_user_by_email(&self, email: &str) -> Result<Option<User>>;
    async fn list_users(&self, limit: Option<i32>, offset: Option<i32>) -> Result<Vec<User>>;
    async fn update_user(&self, id: Uuid, update: UpdateUserDto) -> Result<User>;
    async fn delete_user(&self, id: Uuid) -> Result<()>;
    async fn count_users(&self) -> Result<i64>;
}
