use axum_extra::extract::CookieJar;
use jiff::{SignedDuration, Timestamp};
use tracing::error;
use uuid::Uuid;

use crate::{
    AppState,
    app::{cookies, jwt_token, jwt_token::LoginResponse, sha_hashes},
    errors::{Error, Error::TimeGen},
    models::{RefreshToken, UserDevice},
};

pub async fn init(
    state: &mut AppState,
    mut jar: CookieJar,
    user_id: &Uuid,
    device_name: &String,
) -> Result<(CookieJar, LoginResponse), Error> {
    let device_id_hash_salt = state.secrets_conf.device_id_hash_salt.expose_str();

    let device_hash = jar.get("device_id").and_then(|cookie| {
        let device_id = Uuid::parse_str(cookie.value()).ok()?;
        Some(sha_hashes::device_hash(device_id_hash_salt, &device_id))
    });
    let user_device = match device_hash {
        Some(hash) => UserDevice::filter_by_user_id_and_device_hash(user_id, hash)
            .first()
            .exec(&mut state.db)
            .await
            .map_err(|error| {
                error!(target: "db", %error, "db fetch failed");
                Error::DbFetch
            })?,
        None => None,
    };

    let mut tx = state.db.transaction().await.map_err(|error| {
        error!(target: "db", %error, "db tx begin failed");
        Error::DbTransactionBegin
    })?;

    let cookies_config = &state.cookies_conf;
    let user_device = match user_device {
        Some(mut existing_device) => {
            existing_device.update().exec(&mut tx).await.map_err(|error| {
                error!(target: "db", %error, "db update failed");
                Error::DbUpdate
            })?;
            // todo: invalidate active access/ refresh tokens of same device
            existing_device
        }
        None => {
            let device_id = Uuid::new_v4();
            let device_hash = sha_hashes::device_hash(device_id_hash_salt, &device_id);

            let new_device = toasty::create!(UserDevice { user_id, device_hash, device_name })
                .exec(&mut tx)
                .await
                .map_err(|error| {
                    error!(target: "db", %error, "db insert failed");
                    Error::DbInsert
                })?;

            jar = jar.add(cookies::device_id(cookies_config, &device_id));
            new_device
        }
    };
    let device_id = &user_device.id;

    let raw_refresh_token = blake3::hash(Uuid::new_v4().as_bytes()).to_string();
    let refresh_token_expires_at = Timestamp::now()
        .checked_add(SignedDuration::from_hours(24 * cookies_config.refresh_token_lifetime_in_days))
        .map_err(|_| TimeGen)?;

    let refresh_token = toasty::create!(RefreshToken {
        expires_at: refresh_token_expires_at,
        user_id,
        device_id,
        token_hash: sha_hashes::refresh_token_hash(&raw_refresh_token),
    })
    .exec(&mut tx)
    .await
    .map_err(|error| {
        error!(target: "db", %error, "db insert failed");
        Error::DbInsert
    })?;
    let token_id = &refresh_token.access_token_id;
    let token_family_id = &refresh_token.token_family_id;

    jar = jar.add(cookies::refresh_token(cookies_config, token_family_id, &raw_refresh_token));

    tx.commit().await.map_err(|error| {
        error!(target: "db", %error, "db tx commit failed");
        Error::DbTransactionCommit
    })?;

    let response = jwt_token::generate_token_response(
        &state.jwt_token_conf,
        user_id,
        device_id,
        token_id,
        token_family_id,
    )
    .map_err(|error| {
        error!(target: "jwt", %error, "token generation failed");
        Error::JwtGen
    })?;

    Ok((jar, response))
}
