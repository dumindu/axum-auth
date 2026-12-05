use garde::Validate;
use serde::Deserialize;
use utoipa::ToSchema;

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct VerificationRequest {
    #[garde(email)]
    #[schema(examples("user@mail.com"))]
    pub email: String,

    #[garde(length(equal = 6))]
    #[schema(min_length = 6, max_length = 6, examples("ABC123"))]
    pub code: String,
}
