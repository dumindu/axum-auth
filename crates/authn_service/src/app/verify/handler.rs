use axum::{extract::State, http::StatusCode, response::IntoResponse};
use blake3::hash;
use jiff::Timestamp;
use nats_messages::authn::VerificationEmail;
use tracing::error;

use super::payload::VerificationRequest;
use crate::{
    app::{ValidatedJson, ValidationErrorResponse, verification::Verification},
    errors::{Error, ErrorResponse},
    models::{Registration, User, UserPassword, UserStatus},
    state::AppState,
};

#[utoipa::path(
    post,
    path = "/v1/verify",
    tag = "auth",
    request_body = VerificationRequest,
    responses(
        (status = 200, description = "A successful verification"),
        (status = 400, description = "An invalid payload", body = ErrorResponse),
        (status = 401, description = "An invalid verification code"),
        (status = 410, description = "An expired verification code"),
        (status = 422, description = "An unprocessable payload", body = ValidationErrorResponse),
        (status = 500, description = "An internal failure", body = ErrorResponse)
    )
)]
pub async fn verify(
    State(mut state): State<AppState>,
    ValidatedJson(payload): ValidatedJson<VerificationRequest>,
) -> Result<impl IntoResponse, Error> {
    let email = &payload.email.to_ascii_lowercase();

    let mut registration = match Registration::filter_by_email(email).get(&mut state.db).await {
        Ok(v) => v,
        Err(e) if e.is_record_not_found() => return Ok(StatusCode::OK), // skips if no email match,
        Err(error) => {
            error!(target: "db", %error, "db fetch failed");
            return Err(Error::DbFetch);
        }
    };

    if registration.verification_attempts >= Registration::MAX_ATTEMPTS {
        todo!("wait and try - email")
    }

    if registration.verification_code_expires_at <= Timestamp::now() {
        let verification = Verification::new().map_err(|error| {
            error!(target: "time", %error, "time gen failed");
            Error::TimeGen
        })?;

        toasty::update!(registration {
            verification_code_hash: verification.hash,
            verification_code_expires_at: verification.expires_at,
            verification_attempts: 0,
        })
        .exec(&mut state.db)
        .await
        .map_err(|error| {
            error!(target: "db", %error, "db update failed");
            Error::DbUpdate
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

        return Err(Error::ExpiredCode);
    }

    let code = payload.code.as_bytes();
    if registration.verification_code_hash != hash(code).to_hex().as_bytes().to_vec() {
        toasty::update!(registration { verification_attempts.increment() })
            .exec(&mut state.db)
            .await
            .map_err(|error| {
                error!(target: "db", %error, "db update failed");
                Error::DbUpdate
            })?;

        return Err(Error::InvalidCode);
    }

    let mut tx = state.db.transaction().await.map_err(|error| {
        error!(target: "db", %error, "db tx begin failed");
        Error::DbTransactionBegin
    })?;

    let user = toasty::create!(User { email: email.to_owned(), status: UserStatus::Active })
        .exec(&mut tx)
        .await
        .map_err(|error| {
            error!(target: "db", %error, "db insert failed");
            Error::DbInsert
        })?;

    let _ = toasty::create!(UserPassword {
        password_hash: registration.password_hash.clone(),
        user_id: user.id
    })
    .exec(&mut tx)
    .await
    .map_err(|error| {
        error!(target: "db", %error, "db insert failed");
        Error::DbInsert
    })?;

    registration.delete().exec(&mut tx).await.map_err(|error| {
        error!(target: "db", %error, "db delete failed");
        Error::DbDelete
    })?;

    tx.commit().await.map_err(|error| {
        error!(target: "db", %error, "db tx commit failed");
        Error::DbTransactionCommit
    })?;

    Ok(StatusCode::OK)
}
