use axum::{
    extract::{Path, Query, State},
    response::Json,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::{
    app_state::AppState,
    errors::repository::RepositoryError,
    modules::user::{
        dto::{CreateUserDto, UpdateUserDto},
        model::User,
    },
    utils::response::{ApiResponse, ApiResult, PaginationMeta},
};

#[derive(Debug, Deserialize)]
pub struct ListUsersQuery {
    pub page: Option<i32>,
    pub per_page: Option<i32>,
}

pub async fn create_user(
    State(state): State<AppState>,
    Json(request): Json<CreateUserDto>,
) -> ApiResult<User> {
    let create_request = CreateUserDto {
        name: request.name,
        email: request.email,
    };

    let user = state.user_service.create_user(create_request).await?;
    let response = ApiResponse::created(user);

    Ok(Json(response))
}

pub async fn get_user_by_id(
    State(state): State<AppState>,
    Path(user_id): Path<Uuid>,
) -> ApiResult<User> {
    let user = state
        .user_service
        .get_user_by_id(user_id)
        .await?
        .ok_or_else(|| RepositoryError::NotFound(format!("User with id {user_id} not found")))?;

    let response = ApiResponse::success(user);
    Ok(Json(response))
}

pub async fn update_user(
    State(state): State<AppState>,
    Path(user_id): Path<Uuid>,
    Json(request): Json<UpdateUserDto>,
) -> ApiResult<User> {
    let update_request = UpdateUserDto {
        name: request.name,
        email: request.email,
    };

    let user = state
        .user_service
        .update_user(user_id, update_request)
        .await?;
    let response = ApiResponse::success(user);

    Ok(Json(response))
}

pub async fn delete_user(
    State(state): State<AppState>,
    Path(user_id): Path<Uuid>,
) -> ApiResult<()> {
    state.user_service.delete_user(user_id).await?;
    let response = ApiResponse::no_content();
    Ok(Json(response))
}

pub async fn list_users(
    State(state): State<AppState>,
    Query(query): Query<ListUsersQuery>,
) -> ApiResult<Vec<User>> {
    let page = query.page.unwrap_or(1).max(1);
    let per_page = query.per_page.unwrap_or(20).clamp(1, 100);
    let offset = (page - 1) * per_page;

    // Get total count (you'll need to add this method to your service)
    let total_items = state.user_service.count_users().await?;

    // Get users
    let users = state
        .user_service
        .list_users(Some(per_page), Some(offset))
        .await?;

    let paginated =
        ApiResponse::success_paginated(users, PaginationMeta::new(page, per_page, total_items));

    Ok(Json(paginated))
}
