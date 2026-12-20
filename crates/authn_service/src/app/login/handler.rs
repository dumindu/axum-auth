use std::time::Duration;

use axum::{Json, extract::State, response::IntoResponse};
use axum_extra::extract::cookie::CookieJar;
use tokio::time::timeout;
use tracing::error;

use super::payload::LoginRequest;
use crate::{
    app::{ValidatedJson, ValidationErrorResponse, jwt_token::LoginResponse, password, session},
    errors::{Error, ErrorResponse},
    models::{User, UserStatus},
    state::AppState,
};

#[utoipa::path(
    post,
    path = "/v1/login",
    tag = "auth",
    request_body = LoginRequest,
    responses(
        (
            status = 200, description = "Login successful", body = LoginResponse,
            headers(
                ("Set-Cookie" = String, description = "Returns two cookies:\n\
                1. refresh_token; Secure;HTTP-only;session cookie;Max-Age=7days\n\
                2. device_id; Secure;HTTP-only;Max-Age=90days"),
            )
        ),
        (status = 400, description = "Invalid payload", body = ErrorResponse),
        (status = 401, description = "Invalid credentials", body = ErrorResponse),
        (status = 403, description = "Forbidden request"),
        (status = 422, description = "Unprocessable payload", body = ValidationErrorResponse),
        (status = 500, description = "Internal failure", body = ErrorResponse)
    )
)]
pub async fn login(
    State(mut state): State<AppState>,
    jar: CookieJar,
    ValidatedJson(payload): ValidatedJson<LoginRequest>,
) -> Result<impl IntoResponse, Error> {
    let email = &payload.email.to_ascii_lowercase();

    let user = User::filter_by_email(email)
        .include(User::fields().password())
        .get(&mut state.db)
        .await
        .map_err(|error| {
            if error.is_record_not_found() {
                Error::InvalidCredentials
            } else {
                error!(target: "db", %error, "db fetch failed");
                Error::DbFetch
            }
        })?;

    if user.status.ne(&UserStatus::Active) {
        return Err(Error::Forbidden);
    }

    let pepper = state.secrets_conf.password_pepper.expose_str().to_string();
    let password_string = payload.password;
    let password_hash =
        user.password.get().as_ref().ok_or(Error::InvalidGrant)?.password_hash.clone();

    let permit =
        timeout(Duration::from_secs(1), state.password_hash_semaphore.clone().acquire_owned())
            .await
            .map_err(|_| Error::PasswordHashAcquireTimeout)?
            .map_err(|_| Error::PasswordHashAcquire);
    let password_hash_params = state.password_hash_params.clone();

    let is_valid = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        password::verify(
            pepper.as_bytes(),
            password_string.as_bytes(),
            &password_hash,
            password_hash_params,
        )
    })
    .await
    .map_err(|_| Error::RtBlockingTaskJoin)??;

    if !is_valid {
        return Err(Error::InvalidCredentials);
    }

    let (jar, response) = session::init(&mut state, jar, &user.id, &payload.device_name).await?;

    Ok((jar, Json(response)))
}
