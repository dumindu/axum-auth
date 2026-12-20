use axum::{
    body::Body,
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use utoipa::ToSchema;

#[derive(ToSchema)]
#[schema(examples(r#"{"error": "DB_FETCH_FAILED"}"#))]
pub struct ErrorResponse {
    #[expect(dead_code, reason = "OpenAPI YAML")]
    pub error: Error,
}

#[derive(ToSchema)]
pub enum Error {
    // 503
    // --- password ---
    #[schema(rename = "PASSWORD_HASH_ACQUIRE_TIMEOUT")]
    PasswordHashAcquireTimeout,
    // 500
    // --- db ---
    #[schema(rename = "DB_INSERT_FAILED")]
    DbInsert,
    #[schema(rename = "DB_FETCH_FAILED")]
    DbFetch,
    #[schema(rename = "DB_UPDATE_FAILED")]
    DbUpdate,
    #[schema(rename = "DB_UPSERT_FAILED")]
    DbUpsert,
    #[schema(rename = "DB_DELETE_FAILED")]
    DbDelete,
    #[schema(rename = "DB_TX_BEGIN_FAILED")]
    DbTransactionBegin,
    #[schema(rename = "DB_TX_COMMIT_FAILED")]
    DbTransactionCommit,
    // --- cache ---
    #[schema(rename = "CACHE_SET_FAILED")]
    CacheSet,
    #[schema(rename = "CACHE_EXISTS_FAILED")]
    CacheExists,
    // --- password ---
    #[schema(rename = "PASSWORD_HASH_CONTEXT_FAILED")]
    PasswordHashContext,
    #[schema(rename = "PASSWORD_HASH_ACTION_FAILED")]
    PasswordHashAction,
    #[schema(rename = "PASSWORD_HASH_ACQUIRE_FAILED")]
    PasswordHashAcquire,
    // --- gen ---
    #[schema(rename = "PKCE_GEN_FAILED")]
    PkceGen,
    #[schema(rename = "JWT_GEN_FAILED")]
    JwtGen,
    #[schema(rename = "TIME_GEN_FAILED")]
    TimeGen,
    // --- nats ---
    #[schema(rename = "MSG_GEN_FAILED")]
    MsgGen,
    #[schema(rename = "MSG_PUB_FAILED")]
    MsgPub,
    #[schema(rename = "MSG_ACK_FAILED")]
    MsgAck,
    // --- oauth2 ---
    #[schema(rename = "OAUTH2_EXCHANGE_CODE_FAILED")]
    Oauth2ExchangeCode,
    #[schema(rename = "OAUTH2_JWKS_FAILED")]
    Oauth2Jwks,
    #[schema(rename = "OAUTH2_INVALID_TOKEN")]
    Oauth2InvalidToken,
    #[schema(rename = "OAUTH2_REVOKE_TOKEN_FAILED")]
    Oauth2RevokeToken,
    // --- runtime ---
    #[schema(rename = "RT_BLOCKING_TASK_JOIN_FAILED")]
    RtBlockingTaskJoin,
    // 401
    #[schema(rename = "INVALID_GRANT")]
    InvalidGrant,
    #[schema(rename = "INVALID_CREDENTIALS")]
    InvalidCredentials,
    // --- token ---
    #[schema(rename = "INVALID_TOKEN")]
    InvalidToken,
    #[schema(rename = "INVALID_TOKEN_ISSUER")]
    InvalidTokenIssuer,
    #[schema(rename = "INVALID_TOKEN_AUDIENCE")]
    InvalidTokenAudience,
    #[schema(rename = "NOT_YET_VALID_TOKEN")]
    NotYetValidToken,
    #[schema(rename = "EXPIRED_TOKEN")]
    ExpiredToken,
    #[schema(rename = "BLACKLISTED_TOKEN")]
    BlacklistedToken,
    #[schema(rename = "INVALID_REFRESH_TOKEN")]
    InvalidRefreshToken,
    // --- oauth2 ---
    #[schema(rename = "OAUTH2_INVALID_CALLBACK")]
    Oauth2InvalidCallback,
    // 403
    #[serde(skip)]
    Forbidden,
    // 404
    #[serde(skip)]
    NotFound,
    // 409
    #[schema(rename = "DUPLICATE_ENTITY")]
    DuplicateEntity,
    // 410
    #[schema(rename = "EXPIRED_CODE")]
    ExpiredCode,
    // 422
    #[schema(rename = "INVALID_CODE")]
    InvalidCode,
}

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        let (status, bytes): (StatusCode, &'static [u8]) = match self {
            // 503
            // --- timeout ---
            Error::PasswordHashAcquireTimeout => {
                (StatusCode::SERVICE_UNAVAILABLE, b"{\"error\": \"PASSWORD_HASH_ACQUIRE_TIMEOUT\"}")
            }
            // 500
            // --- db ---
            Error::DbInsert => {
                (StatusCode::INTERNAL_SERVER_ERROR, b"{\"error\": \"DB_INSERT_FAILED\"}")
            }
            Error::DbFetch => {
                (StatusCode::INTERNAL_SERVER_ERROR, b"{\"error\": \"DB_FETCH_FAILED\"}")
            }
            Error::DbUpdate => {
                (StatusCode::INTERNAL_SERVER_ERROR, b"{\"error\": \"DB_UPDATE_FAILED\"}")
            }
            Error::DbUpsert => {
                (StatusCode::INTERNAL_SERVER_ERROR, b"{\"error\": \"DB_UPSERT_FAILED\"}")
            }
            Error::DbDelete => {
                (StatusCode::INTERNAL_SERVER_ERROR, b"{\"error\": \"DB_DELETE_FAILED\"}")
            }
            Error::DbTransactionBegin => {
                (StatusCode::INTERNAL_SERVER_ERROR, b"{\"error\": \"DB_TX_BEGIN_FAILED\"}")
            }
            Error::DbTransactionCommit => {
                (StatusCode::INTERNAL_SERVER_ERROR, b"{\"error\": \"DB_TX_COMMIT_FAILED\"}")
            }
            // --- cache ---
            Error::CacheSet => {
                (StatusCode::INTERNAL_SERVER_ERROR, b"{\"error\": \"CACHE_SET_FAILED\"}")
            }
            Error::CacheExists => {
                (StatusCode::INTERNAL_SERVER_ERROR, b"{\"error\": \"CACHE_EXISTS_FAILED\"}")
            }
            // --- password ---
            Error::PasswordHashContext => (
                StatusCode::INTERNAL_SERVER_ERROR,
                b"{\"error\": \"PASSWORD_HASH_CONTEXT_FAILED\"}",
            ),
            Error::PasswordHashAction => {
                (StatusCode::INTERNAL_SERVER_ERROR, b"{\"error\": \"PASSWORD_HASH_ACTION_FAILED\"}")
            }
            Error::PasswordHashAcquire => (
                StatusCode::INTERNAL_SERVER_ERROR,
                b"{\"error\": \"PASSWORD_HASH_ACQUIRE_FAILED\"}",
            ),
            // --- gen ---
            Error::PkceGen => {
                (StatusCode::INTERNAL_SERVER_ERROR, b"{\"error\": \"PKCE_GEN_FAILED\"}")
            }
            Error::JwtGen => {
                (StatusCode::INTERNAL_SERVER_ERROR, b"{\"error\": \"JWT_GEN_FAILED\"}")
            }
            Error::TimeGen => {
                (StatusCode::INTERNAL_SERVER_ERROR, b"{\"error\": \"TIME_GEN_FAILED\"}")
            }
            // --- nats ---
            Error::MsgGen => {
                (StatusCode::INTERNAL_SERVER_ERROR, b"{\"error\": \"MSG_GEN_FAILED\"}")
            }
            Error::MsgPub => {
                (StatusCode::INTERNAL_SERVER_ERROR, b"{\"error\": \"MSG_PUB_FAILED\"}")
            }
            Error::MsgAck => {
                (StatusCode::INTERNAL_SERVER_ERROR, b"{\"error\": \"MSG_ACK_FAILED\"}")
            }
            // --- oauth2 ---
            Error::Oauth2InvalidCallback => {
                (StatusCode::INTERNAL_SERVER_ERROR, b"{\"error\": \"OAUTH2_INVALID_CALLBACK\"}")
            }
            Error::Oauth2ExchangeCode => {
                (StatusCode::INTERNAL_SERVER_ERROR, b"{\"error\": \"OAUTH2_EXCHANGE_CODE_FAILED\"}")
            }
            Error::Oauth2Jwks => {
                (StatusCode::INTERNAL_SERVER_ERROR, b"{\"error\": \"OAUTH2_JWKS_FAILED\"}")
            }
            Error::Oauth2RevokeToken => {
                (StatusCode::INTERNAL_SERVER_ERROR, b"{\"error\": \"OAUTH2_REVOKE_TOKEN_FAILED\"}")
            }
            // --- runtime ---
            Error::RtBlockingTaskJoin => (
                StatusCode::INTERNAL_SERVER_ERROR,
                b"{\"error\": \"RT_BLOCKING_TASK_JOIN_FAILED\"}",
            ),
            // 401
            Error::InvalidGrant => (StatusCode::UNAUTHORIZED, b"{\"error\": \"INVALID_GRANT\"}"),
            Error::InvalidCredentials => {
                (StatusCode::UNAUTHORIZED, b"{\"error\": \"INVALID_CREDENTIALS\"}")
            }
            // --- token ---
            Error::InvalidToken => (StatusCode::UNAUTHORIZED, b"{\"error\": \"INVALID_TOKEN\"}"),
            Error::InvalidTokenIssuer => {
                (StatusCode::UNAUTHORIZED, b"{\"error\": \"INVALID_TOKEN_ISSUER\"}")
            }
            Error::InvalidTokenAudience => {
                (StatusCode::UNAUTHORIZED, b"{\"error\": \"INVALID_TOKEN_AUDIENCE\"}")
            }
            Error::NotYetValidToken => {
                (StatusCode::UNAUTHORIZED, b"{\"error\": \"NOT_YET_VALID_TOKEN\"}")
            }
            Error::ExpiredToken => (StatusCode::UNAUTHORIZED, b"{\"error\": \"EXPIRED_TOKEN\"}"),
            Error::BlacklistedToken => {
                (StatusCode::UNAUTHORIZED, b"{\"error\": \"BLACKLISTED_TOKEN\"}")
            }
            Error::InvalidRefreshToken => {
                (StatusCode::UNAUTHORIZED, b"{\"error\": \"INVALID_REFRESH_TOKEN\"}")
            }
            // --- oauth2 ---
            Error::Oauth2InvalidToken => {
                (StatusCode::UNAUTHORIZED, b"{\"error\": \"OAUTH2_INVALID_TOKEN\"}")
            }
            // 403
            Error::Forbidden => (StatusCode::FORBIDDEN, b""),
            // 404
            Error::NotFound => (StatusCode::NOT_FOUND, b""),
            // 409
            Error::DuplicateEntity => (StatusCode::CONFLICT, b"{\"error\": \"DUPLICATE_ENTITY\"}"),
            // 410
            Error::ExpiredCode => (StatusCode::GONE, b"{\"error\": \"EXPIRED_CODE\"}"),
            // 422
            Error::InvalidCode => {
                (StatusCode::UNPROCESSABLE_ENTITY, b"{\"error\": \"INVALID_CODE\"}")
            }
        };

        let mut response = Response::new(Body::from(bytes));
        *response.status_mut() = status;
        response
            .headers_mut()
            .insert(header::CONTENT_TYPE, HeaderValue::from_static("application/json"));

        response
    }
}
