use std::time::Duration;

use axum::{extract::State, http::StatusCode, response::IntoResponse};
use nats_messages::authn::VerificationEmail;
use tokio::time::timeout;
use tracing::error;

use super::payload::RegistrationRequest;
use crate::{
    app::{ValidatedJson, ValidationErrorResponse, password, verification::Verification},
    errors::{Error, ErrorResponse},
    models::{Registration, User, UserStatus},
    state::AppState,
};

#[utoipa::path(
    post,
    path = "/v1/register",
    tag = "auth",
    request_body = RegistrationRequest,
    responses(
        (status = 201, description = "Registration successful"),
        (status = 400, description = "Invalid payload", body = ErrorResponse),
        (status = 401, description = "Invalid grant", body = ErrorResponse),
        (status = 403, description = "Forbidden request"),
        (status = 409, description = "Duplicate entity", body = ErrorResponse),
        (status = 422, description = "Unprocessable payload", body = ValidationErrorResponse),
        (status = 500, description = "Internal failure", body = ErrorResponse)
    )
)]
pub async fn register(
    State(mut state): State<AppState>,
    ValidatedJson(payload): ValidatedJson<RegistrationRequest>,
) -> Result<impl IntoResponse, Error> {
    let email = &payload.email.to_ascii_lowercase();

    let user = User::filter_by_email(email)
        .include(User::fields().password())
        .first()
        .exec(&mut state.db)
        .await
        .map_err(|error| {
            error!(target: "db", %error, "db fetch failed");
            Error::DbFetch
        })?;

    if let Some(user) = user {
        return Err(match user {
            user if user.status != UserStatus::Active => Error::Forbidden,
            user if user.password.get().is_none() => Error::InvalidGrant,
            _user => Error::DuplicateEntity,
        });
    }

    let verification_attempts = Registration::filter_by_email(email)
        .select(Registration::fields().verification_attempts())
        .first()
        .exec(&mut state.db)
        .await
        .map_err(|error| {
            error!(target: "db", %error, "db fetch failed");
            Error::DbFetch
        })?;

    if let Some(attempts) = verification_attempts {
        if attempts >= Registration::MAX_ATTEMPTS {
            todo!("wait and try - email")
        }
        return Err(Error::DuplicateEntity);
    }

    let verification = Verification::new().map_err(|error| {
        error!(target: "time", %error, "time gen failed");
        Error::TimeGen
    })?;

    let nats_msg = VerificationEmail {
        email: email.to_owned(),
        code: verification.code,
        expires_at: verification.expires_at.as_second(),
    };
    let nats_msg = rkyv::to_bytes::<rkyv::rancor::Error>(&nats_msg).map_err(|error| {
        error!(target: "rkyv", %error, "rkyv serialize failed");
        Error::MsgGen
    })?;

    state.js.publish("authn.email.verification", nats_msg.to_vec().into()).await.map_err(
        |error| {
            error!(target: "nats", %error, "nats publish failed");
            Error::MsgPub
        },
    )?;

    let pepper = state.secrets_conf.password_pepper.expose_str().to_string();
    let password_string = payload.password;

    let permit =
        timeout(Duration::from_secs(1), state.password_hash_semaphore.clone().acquire_owned())
            .await
            .map_err(|_| Error::PasswordHashAcquireTimeout)?
            .map_err(|_| Error::PasswordHashAcquire);
    let password_hash_params = state.password_hash_params.clone();

    let password_hash = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        password::hash(pepper.as_bytes(), password_string.as_bytes(), password_hash_params)
    })
    .await
    .map_err(|_| Error::RtBlockingTaskJoin)??;

    toasty::create!(Registration {
        email,
        password_hash,
        verification_code_hash: verification.hash,
        verification_code_expires_at: verification.expires_at,
    })
    .exec(&mut state.db)
    .await
    .map_err(|error| {
        error!(target: "db", %error, "db insert failed");
        Error::DbInsert
    })?;

    Ok(StatusCode::CREATED)
}
