use aws_lc_rs::signature::{RSA_PKCS1_2048_8192_SHA256, RsaPublicKeyComponents};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use jiff::Timestamp;
use serde::{Deserialize, de::DeserializeOwned};
use tracing::error;

use crate::{
    errors::Error::{self, Oauth2InvalidToken},
    oauth2_google,
};

const HEADER_ALG: &str = "RS256";

#[derive(Debug, Deserialize)]
pub struct Header {
    pub alg: String,
    pub kid: String,
}

#[expect(dead_code, reason = "todo")]
#[derive(Deserialize)]
pub struct Claims {
    pub sub: String,
    pub aud: String,
    pub iss: String,
    pub iat: u64,
    pub exp: u64,
    pub nonce: String,
    pub email: String,
    pub email_verified: bool,
}

#[expect(dead_code, reason = "todo")]
pub async fn verify_google_token(
    token: &str,
    nonce: &str,
    jwks: &oauth2_google::Jwks,
) -> Result<Claims, Error> {
    let (signed_part, signature) = token.rsplit_once('.').ok_or(Oauth2InvalidToken)?;
    let (header, claims) = signed_part.split_once('.').ok_or(Oauth2InvalidToken)?;

    let header: Header = base64_url_json_decode(header).map_err(|error| {
        error!(target: "oauth2", %error, "base64_url decode failed");
        Oauth2InvalidToken
    })?;
    if header.alg != HEADER_ALG || header.kid.is_empty() {
        Err(Oauth2InvalidToken)?;
    }

    let Some(jwk) = jwks.keys.iter().find(|k| k.kid == header.kid) else {
        return Err(Oauth2InvalidToken)?;
    };
    let n: Vec<u8> = base64_url_decode(&jwk.n).map_err(|error| {
        error!(target: "oauth2", %error, "base64_url decode failed");
        Oauth2InvalidToken
    })?;
    let e: Vec<u8> = base64_url_decode(&jwk.e).map_err(|error| {
        error!(target: "oauth2", %error, "base64_url decode failed");
        Oauth2InvalidToken
    })?;
    let sig: Vec<u8> = base64_url_decode(signature).map_err(|error| {
        error!(target: "oauth2", %error, "base64_url decode failed");
        Oauth2InvalidToken
    })?;

    let key = RsaPublicKeyComponents { n: &n, e: &e };
    key.verify(&RSA_PKCS1_2048_8192_SHA256, signed_part.as_bytes(), &sig).map_err(|error| {
        error!(target: "oauth2", %error, "rsa key verify failed");
        Oauth2InvalidToken
    })?;
    let claims: Claims = base64_url_json_decode(claims).map_err(|error| {
        error!(target: "oauth2", %error, "base64_url decode failed");
        Oauth2InvalidToken
    })?;
    if claims.nonce != nonce
        || claims.exp <= Timestamp::now().as_second() as u64
        || claims.iss != "https://accounts.google.com"
    {
        Err(Oauth2InvalidToken)?;
    }

    Ok(claims)
}

fn base64_url_json_decode<T: DeserializeOwned>(encoded: &str) -> anyhow::Result<T> {
    let json = URL_SAFE_NO_PAD.decode(encoded)?;
    Ok(serde_json::from_slice(&json)?)
}

fn base64_url_decode(encoded: &str) -> anyhow::Result<Vec<u8>> {
    Ok(URL_SAFE_NO_PAD.decode(encoded)?)
}
