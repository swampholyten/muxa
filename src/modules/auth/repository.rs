use super::model::*;
use super::traits::AuthRepositoryTrait;
use crate::errors::Result;
use crate::errors::repository::RepositoryError;
use async_trait::async_trait;
use sqlx::PgPool;
use std::sync::Arc;
use uuid::Uuid;

pub struct AuthRepository {
    pool: Arc<PgPool>,
}

impl AuthRepository {
    pub fn new(pool: Arc<PgPool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl AuthRepositoryTrait for AuthRepository {
    async fn create_credentials(
        &self,
        user_id: Uuid,
        password_hash: &str,
    ) -> Result<AuthCredentials> {
        let query = r#"
            INSERT INTO auth_credentials (user_id, password_hash)
            VALUES ($1, $2)
            RETURNING id, user_id, password_hash, created_at, updated_at
        "#;

        let credentials = sqlx::query_as::<_, AuthCredentials>(query)
            .bind(user_id)
            .bind(password_hash)
            .fetch_one(self.pool.as_ref())
            .await?;

        Ok(credentials)
    }

    async fn find_by_user_id(&self, user_id: Uuid) -> Result<Option<AuthCredentials>> {
        let query = r#"
            SELECT id, user_id, password_hash, created_at, updated_at
            FROM auth_credentials
            WHERE user_id = $1
        "#;

        let result = sqlx::query_as::<_, AuthCredentials>(query)
            .bind(user_id)
            .fetch_optional(self.pool.as_ref())
            .await?;

        Ok(result)
    }

    async fn update_password_hash(&self, user_id: Uuid, new_password_hash: &str) -> Result<()> {
        let query = r#"
            UPDATE auth_credentials
            SET password_hash = $2, updated_at = now()
            WHERE user_id = $1
        "#;

        let result = sqlx::query(query)
            .bind(user_id)
            .bind(new_password_hash)
            .execute(self.pool.as_ref())
            .await?;

        if result.rows_affected() == 0 {
            return Err(RepositoryError::NotFound("User credentials not found".to_string()).into());
        }

        Ok(())
    }

    async fn delete_by_user_id(&self, user_id: Uuid) -> Result<()> {
        let query = "DELETE FROM auth_credentials WHERE user_id = $1";

        sqlx::query(query)
            .bind(user_id)
            .execute(self.pool.as_ref())
            .await?;

        Ok(())
    }
}
