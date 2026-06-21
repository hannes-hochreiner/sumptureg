use testcontainers::{ContainerAsync, runners::AsyncRunner};
use testcontainers_modules::postgres::Postgres;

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
