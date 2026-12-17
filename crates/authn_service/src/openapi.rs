use utoipa::{OpenApi, openapi::OpenApi as OpenApiDoc};

use crate::{
    app::{self, ValidationErrorResponse},
    errors::ErrorResponse,
};

#[derive(OpenApi)]
#[openapi(
    info(title = "Authn Service API", version = "1.0.0"),
    servers(
        (url = "http://localhost:3000", description = "Development")
    ),
    components(schemas(
        ErrorResponse,
        ValidationErrorResponse
    )),
)]
pub struct ApiDoc;

pub fn build_api_doc() -> OpenApiDoc {
    let mut openapi = ApiDoc::openapi();
    openapi.merge(app::register::Api::openapi());
    openapi.merge(app::verify::Api::openapi());
    openapi.merge(app::login::Api::openapi());
    openapi.merge(app::login_with_google::Api::openapi());
    openapi.merge(app::login_callback_google::Api::openapi());
    openapi.merge(app::logout::Api::openapi());
    openapi
}
