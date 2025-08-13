use std::env;

use crate::errors::Result;

#[derive(Debug, Clone)]
pub struct Config {
    pub database_url: String,

    pub service_host: String,
    pub service_port: String,

    pub jwt_secret: String,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        dotenvy::dotenv().ok();

        Ok(Self {
            database_url: env::var("DATABASE_URL")?,

            service_host: env::var("SERVICE_HOST")?,
            service_port: env::var("SERVICE_PORT")?,

            jwt_secret: env::var("JWT_SECRET_KEY")?,
        })
    }
}
