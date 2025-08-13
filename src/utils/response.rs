use crate::errors::Result;
use axum::Json;
use serde::{Deserialize, Serialize};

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
    /// Create a successful resopnse
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            status_code: 200,
            data: Some(data),
            error_message: None,
            pagination: None,
        }
    }

    /// Create a successful paginated resopnse
    pub fn success_paginated(data: T, pagination: PaginationMeta) -> Self {
        Self {
            success: true,
            status_code: 200,
            data: Some(data),
            error_message: None,
            pagination: Some(pagination),
        }
    }

    /// Create a created response (201)
    pub fn created(data: T) -> Self {
        Self {
            success: true,
            status_code: 201,
            data: Some(data),
            error_message: None,
            pagination: None,
        }
    }

    /// Create a no content response (204)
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

impl ApiResponse<()> {
    /// Create an error response with custom status code
    pub fn error_with_code(status_code: u16, error_message: String) -> Self {
        Self {
            success: false,
            status_code,
            data: None,
            error_message: Some(error_message),
            pagination: None,
        }
    }

    /// Create an error response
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

/// Type alias for convenient usage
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
