use axum::{
    Router,
    http::{Method, StatusCode, header},
    response::IntoResponse,
};
use sqlx::{PgPool, postgres::PgPoolOptions};
use tower_http::cors::{Any, CorsLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::{
    config::Config,
    errors::Result,
    modules::{user::repository::UserRepository, *},
};
use std::sync::Arc;

use crate::{app_state::AppState, modules::user::service::UserService};

pub async fn run() -> Result<()> {
    setup_tracing();
    let config = Config::from_env()?;
    let pool = setup_database(&config).await?;
    let app_state = setup_app_state(pool, config.clone())?;

    let app = setup_router(app_state);

    let addr = format!("{}:{}", config.service_host, config.service_port);

    tracing::info!("Server running at {addr}");

    let listener = tokio::net::TcpListener::bind(&addr).await?;

    axum::serve(listener, app).await?;

    Ok(())
}

/// Create the main router
pub fn setup_router(app_state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_methods([Method::GET, Method::POST, Method::PATCH, Method::DELETE])
        .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION])
        .allow_origin(Any);

    Router::new()
        .route("/health", axum::routing::get(health_check))
        .merge(user::router::router())
        .fallback(fallback)
        .with_state(app_state)
        .layer(cors)
}

async fn health_check() -> &'static str {
    "OK"
}

pub async fn fallback() -> Result<impl IntoResponse> {
    Ok((StatusCode::NOT_FOUND, "Not Found"))
}

pub fn setup_tracing() {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .with(
            tracing_subscriber::fmt::layer()
                .with_file(true)
                .with_line_number(true)
                .with_thread_ids(true)
                .with_thread_names(true)
                .with_target(true)
                .with_span_events(tracing_subscriber::fmt::format::FmtSpan::CLOSE),
        )
        .init();
}

pub async fn setup_database(config: &Config) -> Result<PgPool> {
    let pool = PgPoolOptions::new().connect(&config.database_url).await?;
    Ok(pool)
}

pub fn setup_app_state(pool: PgPool, config: Config) -> Result<AppState> {
    // Create repositories
    let user_repository = Arc::new(UserRepository::new(pool.clone().clone()));
    let user_service = Arc::new(UserService::new(user_repository.clone()));

    Ok(AppState::new(config, user_service))
}
