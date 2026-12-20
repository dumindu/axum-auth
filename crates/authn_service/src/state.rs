use std::sync::Arc;

use async_nats::jetstream::Context;
use redis::aio::MultiplexedConnection;
use toasty::Db;
use tokio::sync::Semaphore;

use crate::{CookiesConf, JwtTokenConf, SecretsConf, ServerConf, oauth2_google};

#[derive(Clone)]
pub struct AppState {
    pub db: Db,
    pub cache: MultiplexedConnection,
    pub js: Context,

    pub server_conf: Arc<ServerConf>,
    pub secrets_conf: Arc<SecretsConf>,
    pub jwt_token_conf: Arc<JwtTokenConf>,
    pub cookies_conf: Arc<CookiesConf>,

    pub password_hash_params: argon2::Params,
    pub password_hash_semaphore: Arc<Semaphore>,
    pub oauth2_google: Arc<oauth2_google::Client>,
}
