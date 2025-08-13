use crate::errors::Result;
use axum::{Json, http::StatusCode};
use serde::{Deserialize, Serialize};

/// Represents a standardized API response structure for both successful and error outcomes.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiResponse<T> {
    /// Indicates if the request was successful
    pub success: bool,

    /// HTTP status code
    pub status_code: u16,

    /// The actual data payload (only present on success)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,

    /// Error message (only present on failure)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_message: Option<String>,

    /// Pagination metadata (optional)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pagination: Option<PaginationMeta>,
}

/// Pagination metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaginationMeta {
    /// Current page number (1-based)
    pub current_page: u32,

    /// Number of items per page
    pub per_page: u32,

    /// Total number of items across all pages
    pub total_items: u64,

    /// Total number of pages
    pub total_pages: u32,

    /// Whether there's a next page
    pub has_next_page: bool,

    /// Whether there's a previous page
    pub has_prev_page: bool,

    /// Next page number (if exists)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_page: Option<u32>,

    /// Previous page number (if exists)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prev_page: Option<u32>,
}

impl<T> ApiResponse<T>
where
    T: Serialize,
{
    /// Creates a new `ApiResponse` for a successful operation (HTTP 200 OK).
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            status_code: 200,
            data: Some(data),
            error_message: None,
            pagination: None,
        }
    }

    /// Creates a new `ApiResponse` for a successful paginated response (HTTP 200 OK).
    pub fn success_paginated(data: T, pagination: PaginationMeta) -> Self {
        Self {
            success: true,
            status_code: 200,
            data: Some(data),
            error_message: None,
            pagination: Some(pagination),
        }
    }

    /// Creates a new `ApiResponse` for a successful resource creation (HTTP 201 Created).
    pub fn created(data: T) -> Self {
        Self {
            success: true,
            status_code: 201,
            data: Some(data),
            error_message: None,
            pagination: None,
        }
    }

    /// Creates a new `ApiResponse` for a successful operation with no content (HTTP 204 No Content).
    pub fn no_content(data: T) -> Self {
        Self {
            success: true,
            status_code: 204,
            data: Some(data),
            error_message: None,
            pagination: None,
        }
    }
}

// Specialization for error responses where no data payload is expected.
impl ApiResponse<()> {
    /// Creates a new `ApiResponse` for an error with a specific HTTP status code.
    pub fn error_with_code(status_code: u16, error_message: String) -> Self {
        Self {
            success: false,
            status_code,
            data: None,
            error_message: Some(error_message),
            pagination: None,
        }
    }

    /// Creates a new `ApiResponse` for a general error (HTTP 500 Internal Server Error).
    pub fn error(error_message: String) -> Self {
        Self {
            success: false,
            status_code: 500,
            data: None,
            error_message: Some(error_message),
            pagination: None,
        }
    }
}

/// A convenient type alias for `Result` that directly returns a JSON `ApiResponse`.
pub type ApiResult<T> = Result<Json<ApiResponse<T>>>;

impl PaginationMeta {
    /// Create pagination metadata
    pub fn new(current_page: u32, per_page: u32, total_items: u64) -> Self {
        let total_pages = ((total_items as f64) / (per_page as f64)).ceil() as u32;
        let has_next_page = current_page < total_pages;
        let has_prev_page = current_page > 1;

        Self {
            current_page,
            per_page,
            total_items,
            total_pages,
            has_next_page,
            has_prev_page,
            next_page: if has_next_page {
                Some(current_page + 1)
            } else {
                None
            },
            prev_page: if has_prev_page {
                Some(current_page - 1)
            } else {
                None
            },
        }
    }
}

impl<T> axum::response::IntoResponse for ApiResponse<T>
where
    T: Serialize,
{
    fn into_response(self) -> axum::response::Response {
        if let Ok(status_code) = StatusCode::from_u16(self.status_code) {
            (status_code, Json(self)).into_response()
        } else {
            (StatusCode::INTERNAL_SERVER_ERROR, Json(self)).into_response()
        }
    }
}
