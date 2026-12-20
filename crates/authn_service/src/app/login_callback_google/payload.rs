use garde::Validate;
use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct GoogleCallbackRequest {
    #[garde(length(min = 10, max = 256))]
    #[schema(min_length = 10, max_length = 256, examples("4/0Abc-_ABC123"))]
    pub code: String,

    #[garde(skip)]
    #[schema(examples("44bbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb"))]
    pub state: Uuid,

    #[garde(length(min = 5, max = 255))]
    #[schema(min_length = 5, max_length = 255, examples("iPhone 18 Pro"))]
    pub device_name: String,
}
