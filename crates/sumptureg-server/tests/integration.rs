use axum::body::Body;
use axum::http::{Request, StatusCode};
use std::net::SocketAddr;
use testcontainers::{ContainerAsync, runners::AsyncRunner};
use testcontainers_modules::postgres::Postgres;
use tower::ServiceExt;

async fn setup_db() -> (ContainerAsync<Postgres>, sqlx::PgPool) {
    let container = Postgres::default().start().await.unwrap();
    let host = container.get_host().await.unwrap();
    let port = container.get_host_port_ipv4(5432).await.unwrap();
    let url = format!("postgres://postgres:postgres@{host}:{port}/postgres");
    let pool = sqlx::PgPool::connect(&url).await.unwrap();
    rustend_server::run_migrations(&pool).await.unwrap();
    let mut migrator = sqlx::migrate!("./migrations");
    migrator.set_ignore_missing(true);
    migrator.run(&pool).await.unwrap();
    (container, pool)
}

#[tokio::test]
async fn seed_migration_creates_22_categories() {
    let (_container, pool) = setup_db().await;
    let row: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM revisions WHERE object_type = 'category'"
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(row.0, 22, "expected exactly 22 seeded categories");
}

#[tokio::test]
async fn seed_migration_is_idempotent() {
    let (_container, pool) = setup_db().await;
    // Running migrations again should not create duplicates
    let mut migrator = sqlx::migrate!("./migrations");
    migrator.set_ignore_missing(true);
    migrator.run(&pool).await.unwrap();
    let row: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM revisions WHERE object_type = 'category'"
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(row.0, 22);
}

#[tokio::test]
async fn categories_are_in_a_transaction() {
    let (_container, pool) = setup_db().await;
    let row: (i64,) = sqlx::query_as(
        "SELECT COUNT(DISTINCT tr.revision_id)
         FROM transaction_revisions tr
         JOIN revisions r ON r.id = tr.revision_id
         WHERE r.object_type = 'category'"
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(row.0, 22, "all 22 categories must be linked to a transaction");
}

async fn build_app(pool: sqlx::PgPool) -> axum::Router {
    use sumptureg_server::{auth::IpAuthProvider, config::{Config, DeviceConfig, UserConfig}};

    let config = Config {
        database_url: String::new(),
        bind_address: String::new(),
        trust_real_ip: false,
        users: vec![UserConfig {
            name: "Test".into(),
            user_id: "aaaaaaaa-0000-0000-0000-000000000001".into(),
            devices: vec![DeviceConfig {
                ip: "10.0.0.1".into(),
                client_id: "bbbbbbbb-0000-0000-0000-000000000001".into(),
            }],
        }],
    };
    let auth = IpAuthProvider::from_config(&config).unwrap();
    let store = rustend_server::ServerStore::new(pool, auth);
    axum::Router::new()
        .nest("/api", rustend_server::router(store))
        .fallback(sumptureg_server::assets::static_handler)
}

#[tokio::test]
async fn whoami_known_ip_returns_200() {
    let (_container, pool) = setup_db().await;
    let app = build_app(pool).await;
    let resp = app
        .oneshot(
            Request::builder()
                .uri("/api/whoami")
                .extension(axum::extract::ConnectInfo(
                    SocketAddr::from(([10, 0, 0, 1], 54321)),
                ))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn whoami_unknown_ip_returns_401() {
    let (_container, pool) = setup_db().await;
    let app = build_app(pool).await;
    let resp = app
        .oneshot(
            Request::builder()
                .uri("/api/whoami")
                .extension(axum::extract::ConnectInfo(
                    SocketAddr::from(([192, 168, 1, 99], 54321)),
                ))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}
