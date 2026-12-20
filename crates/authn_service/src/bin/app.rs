use std::{sync::Arc, time::Duration};

use async_nats::{ConnectOptions, jetstream};
use authn_service::{AppConf, AppState, models::*, oauth2_google, routes};
use mimalloc::MiMalloc;
use tokio::sync::Semaphore;
use tracing::info;
use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};

#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| {
        "info,tower_http=warn,axum=warn,toasty=warn,tokio_postgres=warn,async-nats=warn".into()
    });

    tracing_subscriber::registry()
        .with(filter)
        .with(
            tracing_subscriber::fmt::layer()
                .json()
                .flatten_event(true)
                .with_target(false)
                .with_current_span(false),
        )
        .init();

    let conf = AppConf::init();

    let db = toasty::Db::builder()
        .models(toasty::models!(
            OauthChallenge,
            RefreshToken,
            Registration,
            SecurityAuditLog,
            User,
            UserDevice,
            UserIdentity,
            UserPasskey,
            UserPassword,
            WebauthnChallenge
        ))
        .connect(&conf.db.to_database_url())
        .await?;

    let cache_client = redis::Client::open(conf.cache.to_database_url())?;
    let cache = cache_client.get_multiplexed_async_connection().await?;

    let nats_options =
        ConnectOptions::with_nkey(conf.nats.user_private_key.expose_str().to_owned());
    let nats = async_nats::connect_with_options(conf.nats.to_addr(), nats_options).await?;
    let js = jetstream::new(nats);

    let http_client = reqwest::Client::builder()
        .pool_max_idle_per_host(conf.http_client.max_idle_per_host)
        .pool_idle_timeout(Duration::from_secs(conf.http_client.pool_idle_timeout_in_secs))
        .connect_timeout(Duration::from_secs(conf.http_client.connect_timeout_in_secs))
        .timeout(Duration::from_secs(conf.http_client.timeout_in_secs))
        .build()?;

    let google_oauth2 =
        oauth2_google::Client::new(&conf.oauth2.google, &conf.oauth2.redirect_host, http_client);

    let addr = conf.server.to_addr();
    let state = AppState {
        db,
        cache,
        js,
        server_conf: Arc::new(conf.server),
        secrets_conf: Arc::new(conf.secrets),
        jwt_token_conf: Arc::new(conf.jwt),
        cookies_conf: Arc::new(conf.cookies),
        password_hash_params: argon2::Params::new(conf.password_hash.m_cost, 2, 1, None)?,
        password_hash_semaphore: Arc::new(Semaphore::new(conf.password_hash.semaphore)),
        oauth2_google: Arc::new(google_oauth2),
    };

    info!(%addr, "Starting server");

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    let app = routes::init(state);
    axum::serve(listener, app).await?;

    Ok(())
}
