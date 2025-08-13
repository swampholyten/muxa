use axum::{
    Router,
    routing::{delete, get, patch, post},
};

use crate::{app_state::AppState, modules::user::handlers};

fn user_routes() -> Router<AppState> {
    Router::new()
        .route("/", post(handlers::create_user))
        .route("/", get(handlers::list_users))
        .route("/{id}", get(handlers::get_user_by_id))
        .route("/{id}", patch(handlers::update_user))
        .route("/{id}", delete(handlers::delete_user))
}

pub fn router() -> Router<AppState> {
    Router::new().nest("/users", user_routes())
}
