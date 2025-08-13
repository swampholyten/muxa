use std::sync::Arc;

use crate::modules::user::traits::UserServiceTrait;

use super::config::Config;

#[derive(Clone)]
pub struct AppState {
    /// Global application configuration.
    pub config: Config,
    /// Service handling user-related logic.
    pub user_service: Arc<dyn UserServiceTrait>,
}

impl AppState {
    pub fn new(config: Config, user_service: Arc<dyn UserServiceTrait>) -> Self {
        Self {
            config,
            user_service,
        }
    }
}
