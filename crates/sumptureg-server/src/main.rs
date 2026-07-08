use sumptureg_server::{auth, config, assets};
use std::net::SocketAddr;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    let config_path = std::env::var("SUMPTUREG_CONFIG")
        .unwrap_or_else(|_| "config.toml".into());
    let config = config::Config::load(&config_path).expect("failed to load config");
    let auth_provider = auth::IpAuthProvider::from_config(&config)
        .expect("invalid auth config");
    let pool = sqlx::PgPool::connect(&config.database_url)
        .await
        .expect("failed to connect to database");
    rustend_server::run_migrations(&pool).await
        .expect("rustend migrations failed");
    sqlx::migrate!("./migrations")
        .set_ignore_missing(true)
        .run(&pool)
        .await
        .expect("sumptureg migrations failed");
    let store = {
        let s = rustend_server::ServerStore::new(pool, auth_provider);
        if config.trust_real_ip { s.trust_real_ip() } else { s }
    };
    let app = axum::Router::new()
        .nest("/api", rustend_server::router(store))
        .fallback(assets::static_handler);
    let listener = tokio::net::TcpListener::bind(&config.bind_address)
        .await
        .expect("failed to bind");
    tracing::info!("listening on {}", config.bind_address);
    axum::serve(listener, app.into_make_service_with_connect_info::<SocketAddr>())
        .await
        .expect("server error");
}
