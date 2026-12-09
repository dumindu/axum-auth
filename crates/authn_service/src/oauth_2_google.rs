use aws_lc_rs::signature::{RSA_PKCS1_2048_8192_SHA256, RsaPublicKeyComponents};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use jiff::Timestamp;
use reqwest::{
    Client as HttpClient, Url,
    header::{CONTENT_TYPE, HeaderValue},
};
use serde::{Deserialize, de::DeserializeOwned};

use crate::{GoogleOAuth2Conf, config::SecretString};

const FORM_HEADER: HeaderValue = HeaderValue::from_static("application/x-www-form-urlencoded");
const HEADER_ALG: &str = "RS256";

#[derive(Clone)]
struct Config {
    client_id: SecretString,
    client_secret: SecretString,
    redirect_uri: String,
    issuer: String,
}

#[derive(thiserror::Error, Debug)]
pub enum ErrorKind {
    #[error("INVALID_TOKEN")]
    InvalidToken,
}

#[derive(Clone)]
pub struct Client {
    http: HttpClient,
    config: Config,
    auth_url: Url,
    token_url: Url,
    revoke_url: Url,
    jwk_url: Url,
}

impl Client {
    pub fn new(conf: &GoogleOAuth2Conf, redirect_host: &str, http: HttpClient) -> Self {
        let config = Config {
            client_id: conf.client_id.clone(),
            client_secret: conf.client_secret.clone(),
            redirect_uri: format!("{}/v1/google/login/callback", redirect_host),
            issuer: "https://accounts.google.com".to_owned(),
        };

        let mut auth_url = Url::parse("https://accounts.google.com/o/oauth2/v2/auth").unwrap();
        let token_url = Url::parse("https://oauth2.googleapis.com/token").unwrap();
        let revoke_url = Url::parse("https://oauth2.googleapis.com/revoke").unwrap();
        let jwk_url = Url::parse("https://www.googleapis.com/oauth2/v3/certs").unwrap();

        auth_url
            .query_pairs_mut()
            .append_pair("client_id", config.client_id.expose_str())
            .append_pair("access_type", "offline")
            .append_pair("scope", "openid email")
            .append_pair("response_type", "code")
            .append_pair("code_challenge_method", "S256")
            .append_pair("redirect_uri", &config.redirect_uri);

        Self { http, config, auth_url, token_url, revoke_url, jwk_url }
    }

    pub async fn authorization_url(&self, state: &str, nonce: &str, challenge: &str) -> Url {
        let mut url = self.auth_url.clone();
        url.query_pairs_mut()
            .append_pair("state", state)
            .append_pair("nonce", nonce)
            .append_pair("code_challenge", challenge);
        url
    }

    pub async fn exchange_code(&self, code: &str, code_verifier: &str) -> anyhow::Result<Token> {
        let body = [
            ("client_id", self.config.client_id.expose_str()),
            ("client_secret", self.config.client_secret.expose_str()),
            ("code", code),
            ("code_verifier", code_verifier),
            ("grant_type", "authorization_code"),
            ("redirect_uri", &self.config.redirect_uri),
        ];

        let resp = self
            .http
            .post(self.token_url.clone())
            .header(CONTENT_TYPE, FORM_HEADER)
            .form(&body)
            .send()
            .await?
            .error_for_status()?;
        let token = resp.json::<Token>().await?;

        Ok(token)
    }

    pub async fn revoke_token(&self, token: &str) -> anyhow::Result<()> {
        let _ = self
            .http
            .post(self.revoke_url.clone())
            .header(CONTENT_TYPE, FORM_HEADER)
            .form(&[("token", token)])
            .send()
            .await?
            .error_for_status()?;

        Ok(())
    }

    pub async fn jwk(&self) -> anyhow::Result<Jwks> {
        let resp = self.http.get(self.jwk_url.clone()).send().await?.error_for_status()?;
        let jwks = resp.json::<Jwks>().await?;

        Ok(jwks)
    }

    pub async fn verify_token(
        &self,
        token: &str,
        nonce: &str,
        jwks: &Jwks,
    ) -> anyhow::Result<TokenClaims> {
        let (signed_part, signature) = token.rsplit_once('.').ok_or(ErrorKind::InvalidToken)?;
        let (header, claims) = signed_part.split_once('.').ok_or(ErrorKind::InvalidToken)?;

        let header: TokenHeader = base64_url_json_decode(header)?;
        if header.alg != HEADER_ALG || header.kid.is_empty() {
            Err(ErrorKind::InvalidToken)?;
        }

        let Some(jwk) = jwks.keys.iter().find(|k| k.kid == header.kid) else {
            return Err(ErrorKind::InvalidToken)?;
        };
        let n: Vec<u8> = base64_url_decode(&jwk.n)?;
        let e: Vec<u8> = base64_url_decode(&jwk.e)?;
        let sig: Vec<u8> = base64_url_decode(signature)?;

        let key = RsaPublicKeyComponents { n: &n, e: &e };
        key.verify(&RSA_PKCS1_2048_8192_SHA256, signed_part.as_bytes(), &sig)?;

        let claims: TokenClaims = base64_url_json_decode(claims)?;
        if claims.nonce != nonce
            || claims.exp <= Timestamp::now().as_second() as u64
            || claims.iss != self.config.issuer
        {
            Err(ErrorKind::InvalidToken)?;
        }

        Ok(claims)
    }
}

#[derive(Debug, Deserialize)]
struct Token {
    pub access_token: String,
}

#[derive(Debug, Deserialize)]
struct TokenHeader {
    pub alg: String,
    pub kid: String,
}

#[derive(Deserialize)]
struct TokenClaims {
    pub sub: String,
    pub aud: String,
    pub iss: String,
    pub iat: u64,
    pub exp: u64,
    pub nonce: String,
    pub email: String,
    pub email_verified: bool,
}

#[derive(Deserialize)]
struct Jwks {
    pub keys: Vec<Jwk>,
}

#[derive(Deserialize)]
struct Jwk {
    pub kid: String,
    pub n: String,
    pub e: String,
}

fn base64_url_json_decode<T: DeserializeOwned>(encoded: &str) -> anyhow::Result<T> {
    let json = URL_SAFE_NO_PAD.decode(encoded)?;
    Ok(serde_json::from_slice(&json)?)
}

fn base64_url_decode(encoded: &str) -> anyhow::Result<Vec<u8>> {
    Ok(URL_SAFE_NO_PAD.decode(encoded)?)
}
