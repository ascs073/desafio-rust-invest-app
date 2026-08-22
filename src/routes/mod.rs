pub mod auth;
pub mod asset;
pub mod home;

use axum::http::StatusCode;

pub async fn not_found() -> StatusCode {
    StatusCode::NOT_FOUND
}