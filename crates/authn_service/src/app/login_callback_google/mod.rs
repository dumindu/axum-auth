mod handler;
mod payload;

use axum::{Router, routing::post};
use utoipa::OpenApi;

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new().route("/", post(handler::login_callback_google))
}

#[derive(OpenApi)]
#[openapi(
    paths(handler::login_callback_google),
    components(schemas(payload::GoogleCallbackRequest))
)]
pub struct Api;
