use super::model::*;
use super::traits::*;
use crate::errors::repository::RepositoryError;
use crate::{
    errors::Result,
    modules::user::dto::{CreateUserDto, UpdateUserDto},
};
use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

pub struct UserRepository {
    pool: PgPool,
}

impl UserRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl UserRepositoryTrait for UserRepository {
    async fn create(&self, user: CreateUserDto) -> Result<User> {
        let query = r#"
            INSERT INTO users (email, name)
            VALUES ($1, $2)
            RETURNING id, email, name, created_at, updated_at
        "#;

        let user_record = sqlx::query_as::<_, User>(query)
            .bind(&user.email)
            .bind(&user.name)
            .fetch_one(&self.pool)
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Ok(user_record)
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<User>> {
        let query = r#"
            SELECT id, email, name, created_at, updated_at
            FROM users
            WHERE id = $1
        "#;

        let result = sqlx::query_as::<_, User>(query)
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| RepositoryError::NotFound(e.to_string()))?;

        Ok(result)
    }

    async fn find_by_email(&self, email: &str) -> Result<Option<User>> {
        let query = r#"
            SELECT id, email, name, created_at, updated_at
            FROM users
            WHERE email = $1
        "#;

        let result = sqlx::query_as::<_, User>(query)
            .bind(email)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| RepositoryError::NotFound(e.to_string()))?;

        Ok(result)
    }

    async fn find_by_username(&self, username: &str) -> Result<Option<User>> {
        // Assuming username is the same as name field
        let query = r#"
            SELECT id, email, name, created_at, updated_at
            FROM users
            WHERE name = $1
        "#;

        let result = sqlx::query_as::<_, User>(query)
            .bind(username)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| RepositoryError::NotFound(e.to_string()))?;

        Ok(result)
    }

    async fn update(&self, id: Uuid, update: UpdateUserDto) -> Result<User> {
        let query = r#"
            UPDATE users
            SET 
                email = COALESCE($2, email),
                name = COALESCE($3, name),
                updated_at = now()
            WHERE id = $1
            RETURNING id, email, name, created_at, updated_at
        "#;

        let user_record = sqlx::query_as::<_, User>(query)
            .bind(id)
            .bind(&update.email)
            .bind(&update.name)
            .fetch_one(&self.pool)
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Ok(user_record)
    }

    async fn delete(&self, id: Uuid) -> Result<()> {
        let query = "DELETE FROM users WHERE id = $1";

        let result = sqlx::query(query)
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        if result.rows_affected() == 0 {
            return Err(RepositoryError::NotFound(format!("User with id {id} not found")).into());
        }

        Ok(())
    }

    async fn list(&self, limit: Option<i32>, offset: Option<i32>) -> Result<Vec<User>> {
        let limit = limit.unwrap_or(50); // Default limit
        let offset = offset.unwrap_or(0); // Default offset

        let query = r#"
            SELECT id, email, name, created_at, updated_at
            FROM users
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
        "#;

        let users = sqlx::query_as::<_, User>(query)
            .bind(limit)
            .bind(offset)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Ok(users)
    }

    async fn count(&self) -> Result<i64> {
        let query = "SELECT COUNT(*) as count FROM users";

        let result: (i64,) = sqlx::query_as(query)
            .fetch_one(&self.pool)
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Ok(result.0)
    }
}
