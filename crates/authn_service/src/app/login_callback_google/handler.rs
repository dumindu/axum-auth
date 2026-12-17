use axum::{
    Json,
    extract::{Query, State},
    response::IntoResponse,
};
use axum_extra::extract::CookieJar;
use jiff::Timestamp;
use tracing::{error, info, warn};
use uuid::Uuid;

use super::query::GoogleCallbackQuery;
use crate::{
    AppState,
    app::{jwt_token::LoginResponse, oauth2_tokens, session},
    errors::{Error, ErrorResponse},
    models::{OauthChallenge, User, UserIdentity, UserStatus},
};

const PROVIDER: &str = "google";
const FLOW_TYPE: &str = "login";

#[utoipa::path(
    get,
    path = "/v1/google/login/callback",
    tag = "auth",
    params(GoogleCallbackQuery),
    responses(
        (
            status = 200, description = "Login successful", body = LoginResponse,
            headers(
                ("Set-Cookie" = String, description = "Returns two cookies:\n\
                1. refresh_token; Secure;HTTP-only;session cookie;Max-Age=7days\n\
                2. device_id; Secure;HTTP-only;Max-Age=90days"),
            )
        ),
        (status = 400, description = "Invalid query", body = ErrorResponse),
        (status = 401, description = "Unauthorized request", body = ErrorResponse),
        (status = 403, description = "Forbidden request"),
        (status = 500, description = "Internal failure", body = ErrorResponse)
    )
)]
pub async fn login_callback_google(
    State(mut state): State<AppState>,
    jar: CookieJar,
    Query(query): Query<GoogleCallbackQuery>,
) -> Result<impl IntoResponse, Error> {
    if let Some(error) = query.error {
        error!(target: "oauth2", %error, "login callback failed");
        return Err(Error::Oauth2InvalidCallback);
    }

    let Some(code) = query.code else {
        return Err(Error::Oauth2InvalidCallback);
    };

    let Some(state_uuid) = query.state.as_deref().and_then(|s| Uuid::parse_str(s).ok()) else {
        return Err(Error::Oauth2InvalidCallback);
    };

    let challenge =
        OauthChallenge::get_by_state(&mut state.db, &state_uuid).await.map_err(|error| {
            if error.is_record_not_found() {
                warn!(target: "oauth2", "db fetch failed-challenge");
                Error::Forbidden
            } else {
                error!(target: "db", %error, "db fetch failed");
                Error::DbFetch
            }
        })?;

    if challenge.provider != PROVIDER
        || challenge.flow_type != FLOW_TYPE
        || challenge.nonce.is_none()
    {
        warn!(target: "oauth2", "provider check failed");
        return Err(Error::Oauth2InvalidCallback);
    }
    let nonce = challenge.nonce.unwrap().to_string();

    let token = state.oauth2_google.exchange_code(&code, &challenge.code_verifier).await.map_err(
        |error| {
            error!(target: "oauth2", %error, "exchange code call failed");
            Error::Oauth2ExchangeCode
        },
    )?;

    state.oauth2_google.revoke_token(&token.access_token).await.map_err(|error| {
        error!(target: "oauth2", %error, "revoke token call failed");
        Error::Oauth2RevokeToken
    })?;

    // TODO: Support Cache
    let jwks = state.oauth2_google.jwks().await.map_err(|error| {
        error!(target: "oauth2", %error, "jwk call failed");
        Error::Oauth2Jwks
    })?;

    let claims = oauth2_tokens::verify_google_token(&token.id_token, &nonce, &jwks).await?;

    challenge.delete().exec(&mut state.db).await.map_err(|error| {
        error!(target: "db", %error, "db delete failed");
        Error::DbDelete
    })?;

    let email: &str = &claims.email;
    let sub: &str = &claims.sub;

    let user = User::filter_by_email(email).first().exec(&mut state.db).await.map_err(|error| {
        error!(target: "db", %error, "db fetch failed");
        Error::DbFetch
    })?;

    let Some(user) = user else {
        let now = Timestamp::now();
        let new_user = toasty::create!(User {
            email: email.to_owned(),
            status: UserStatus::Active,
            identity: [{
                id: Uuid::now_v7(),
                created_at: now,
                provider: PROVIDER,
                provider_sub_id: sub
            }],
        })
        .exec(&mut state.db)
        .await
        .map_err(|error| {
            error!(target: "db", %error, "db insert failed");
            Error::DbInsert
        })?;

        info!(id = %new_user.id, "user created");

        let (jar, response) =
            session::init(&mut state, jar, &new_user.id, &"TODO".to_owned()).await?;
        return Ok((jar, Json(response)));
    };

    if user.status.ne(&UserStatus::Active) {
        return Err(Error::Forbidden);
    }

    let _identity = UserIdentity::upsert_by_provider_and_provider_sub_id(PROVIDER, sub)
        .user_id(user.id)
        .exec(&mut state.db)
        .await
        .map_err(|error| {
            error!(target: "db", %error, "db insert failed");
            Error::DbUpsert
        })?;

    let (jar, response) = session::init(&mut state, jar, &user.id, &"TODO".to_owned()).await?;
    Ok((jar, Json(response)))
}
