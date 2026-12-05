mod handler;
mod payload;

use axum::{Router, routing::post};
use utoipa::OpenApi;

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new().route("/", post(handler::verify))
}

#[derive(OpenApi)]
#[openapi(paths(handler::verify), components(schemas(payload::VerificationRequest)))]
pub struct Api;
