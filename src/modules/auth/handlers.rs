// use super::{dto::*, model::*};
// use crate::{
//     app_state::AppState,
//     utils::auth::RequireAuth,
//     utils::jwt::TokenPair,
//     utils::response::{ApiResponse, ApiResult},
// };
// use axum::{
//     extract::{Path, State},
//     response::Json,
// };
// use uuid::Uuid;
//
// pub async fn register(
//     State(state): State<AppState>,
//     Json(request): Json<RegisterDto>,
// ) -> ApiResult<AuthResponse> {
//     let auth_response = state.auth_service.register(request).await?;
//     let response = ApiResponse::created(auth_response);
//     Ok(Json(response))
// }
//
// pub async fn login(
//     State(state): State<AppState>,
//     Json(request): Json<LoginDto>,
// ) -> ApiResult<AuthResponse> {
//     let auth_response = state.auth_service.login(request).await?;
//     let response = ApiResponse::success(auth_response);
//     Ok(Json(response))
// }
//
// pub async fn refresh_token(
//     State(state): State<AppState>,
//     Json(request): Json<RefreshTokenDto>,
// ) -> ApiResult<TokenPair> {
//     let tokens = state
//         .auth_service
//         .refresh_token(&request.refresh_token)
//         .await?;
//     let response = ApiResponse::success(tokens);
//     Ok(Json(response))
// }
//
// pub async fn change_password(
//     State(state): State<AppState>,
//     RequireAuth(user_id): RequireAuth,
//     Json(request): Json<ChangePasswordDto>,
// ) -> ApiResult<()> {
//     state.auth_service.change_password(user_id, request).await?;
//     let response = ApiResponse::no_content();
//     Ok(Json(response))
// }
//
// pub async fn me(
//     State(state): State<AppState>,
//     RequireAuth(user_id): RequireAuth,
// ) -> ApiResult<crate::modules::user::model::User> {
//     let user = state
//         .user_service
//         .get_user_by_id(user_id)
//         .await?
//         .ok_or_else(|| crate::errors::AppError::NotFound("User not found".to_string()))?;
//
//     let response = ApiResponse::success(user);
//     Ok(Json(response))
// }
//
// pub async fn logout(RequireAuth(_user_id): RequireAuth) -> ApiResult<()> {
//     // With stateless JWT, logout is handled client-side by removing tokens
//     // In a production app, you might want to implement a token blacklist
//     let response = ApiResponse::no_content();
//     Ok(Json(response))
// }
