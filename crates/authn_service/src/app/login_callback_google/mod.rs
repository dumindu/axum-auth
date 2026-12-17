mod handler;
mod query;

use axum::{Router, routing::get};
use utoipa::OpenApi;

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new().route("/", get(handler::login_callback_google))
}

#[derive(OpenApi)]
#[openapi(paths(handler::login_callback_google))]
pub struct Api;
