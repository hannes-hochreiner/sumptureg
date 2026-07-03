# SumptuReg Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a two-user shared offline-first expense tracker PWA with a Leptos/WASM frontend, Rustend/PostgreSQL backend, and IP-based VPN authentication, deployed as a single Nix-packaged binary.

**Architecture:** A Cargo workspace with three crates — `sumptureg-core` (shared types), `sumptureg-server` (Axum + Rustend server that serves the embedded WASM frontend), and `sumptureg-app` (Leptos CSR frontend using Rustend client for offline IndexedDB storage and sync). The server embeds the Trunk-compiled frontend via `rust-embed` and serves it at `/`; Rustend API routes are mounted at `/api/`.

**Tech Stack:** Rust 2024 edition, Leptos 0.8.19 (CSR), Rustend (git), Axum 0.8, sqlx 0.8, PostgreSQL, IndexedDB, Trunk, rust-embed 8, Nix/fenix.

## Global Constraints

- `edition = "2024"` in every `Cargo.toml`
- Leptos: `0.8`, `features = ["csr"]` — no SSR
- Rustend git dependency: `{ git = "https://github.com/hannes-hochreiner/rustend", branch = "main" }`
- Rustend API mounted at `/api/`; frontend at `/` — client uses `server_url = "/api"`
- `expense.date` stored as ISO 8601 string `"YYYY-MM-DD"`; `expense.category_id` stored as UUID string
- Default currency: `"EUR"`
- 22 predefined categories seeded via SQL migration with prefix `c0000000-0000-0000-0000-`
- System/seed client UUID: `00000000-0000-0000-0000-000000000000`
- Category seed uses migration version 4 (Rustend occupies 1–3)

---

## File Map

```
sumptureg/
├── Cargo.toml                                     # workspace
├── crates/
│   ├── sumptureg-core/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── expense.rs
│   │       └── category.rs
│   ├── sumptureg-server/
│   │   ├── Cargo.toml
│   │   ├── config.toml.example
│   │   ├── migrations/
│   │   │   └── 004_seed_categories.sql
│   │   └── src/
│   │       ├── main.rs
│   │       ├── config.rs
│   │       ├── auth.rs
│   │       └── assets.rs
│   └── sumptureg-app/
│       ├── Cargo.toml
│       ├── Trunk.toml
│       ├── index.html
│       ├── manifest.json
│       ├── sw.js
│       └── src/
│           ├── main.rs
│           ├── repository.rs
│           ├── sync.rs
│           ├── app.rs
│           ├── pages/
│           │   ├── mod.rs
│           │   ├── entry.rs
│           │   ├── summary.rs
│           │   ├── categories.rs
│           │   └── conflicts.rs
│           └── components/
│               ├── mod.rs
│               └── status_indicator.rs
```

---

## Task 1: Workspace Scaffold + sumptureg-core

**Files:**
- Create: `Cargo.toml` (workspace root)
- Create: `crates/sumptureg-core/Cargo.toml`
- Create: `crates/sumptureg-core/src/lib.rs`
- Create: `crates/sumptureg-core/src/expense.rs`
- Create: `crates/sumptureg-core/src/category.rs`

**Interfaces:**
- Produces: `sumptureg_core::Expense`, `sumptureg_core::Category` (used by all three crates)

- [ ] **Step 1: Write tests for Expense**

Create `crates/sumptureg-core/src/expense.rs` with tests first:

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Expense {
    pub amount: f64,
    pub currency: String,
    pub date: String,        // "YYYY-MM-DD"
    pub category_id: String, // UUID as string
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expense_serializes_to_json() {
        let e = Expense {
            amount: 12.50,
            currency: "EUR".into(),
            date: "2026-06-21".into(),
            category_id: "c0000000-0000-0000-0000-000000000001".into(),
        };
        let json = serde_json::to_string(&e).unwrap();
        assert!(json.contains("\"amount\":12.5"));
        assert!(json.contains("\"currency\":\"EUR\""));
        assert!(json.contains("\"date\":\"2026-06-21\""));
    }

    #[test]
    fn expense_roundtrip() {
        let e = Expense {
            amount: 99.99,
            currency: "USD".into(),
            date: "2026-01-15".into(),
            category_id: "c0000000-0000-0000-0000-000000000005".into(),
        };
        let json = serde_json::to_string(&e).unwrap();
        let back: Expense = serde_json::from_str(&json).unwrap();
        assert_eq!(e, back);
    }
}
```

- [ ] **Step 2: Write tests for Category**

Create `crates/sumptureg-core/src/category.rs`:

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Category {
    pub name: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn category_roundtrip() {
        let c = Category { name: "Transport".into() };
        let json = serde_json::to_string(&c).unwrap();
        let back: Category = serde_json::from_str(&json).unwrap();
        assert_eq!(c, back);
    }

    #[test]
    fn category_name_preserved() {
        let c = Category { name: "Home improvement".into() };
        let v: serde_json::Value = serde_json::to_value(&c).unwrap();
        assert_eq!(v["name"], "Home improvement");
    }
}
```

- [ ] **Step 3: Create workspace Cargo.toml**

```toml
[workspace]
members = ["crates/sumptureg-core"]
resolver = "2"

[workspace.dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

- [ ] **Step 4: Create sumptureg-core Cargo.toml**

```toml
[package]
name = "sumptureg-core"
version = "0.1.0"
edition = "2024"

[dependencies]
serde = { workspace = true }
serde_json = { workspace = true }
```

- [ ] **Step 5: Create lib.rs**

```rust
pub mod expense;
pub mod category;

pub use expense::Expense;
pub use category::Category;
```

- [ ] **Step 6: Run tests to verify they pass**

```bash
cargo test -p sumptureg-core
```

Expected output:
```
running 4 tests
test expense::tests::expense_serializes_to_json ... ok
test expense::tests::expense_roundtrip ... ok
test category::tests::category_roundtrip ... ok
test category::tests::category_name_preserved ... ok
test result: ok. 4 passed; 0 failed
```

- [ ] **Step 7: Commit**

```bash
git add Cargo.toml crates/sumptureg-core/
git commit -m "feat: add workspace scaffold and sumptureg-core shared types"
```

---

## Task 2: sumptureg-server — Config & Auth

**Files:**
- Create: `crates/sumptureg-server/Cargo.toml`
- Create: `crates/sumptureg-server/config.toml.example`
- Create: `crates/sumptureg-server/src/config.rs`
- Create: `crates/sumptureg-server/src/auth.rs`
- Create: `crates/sumptureg-server/src/main.rs` (skeleton, no binary yet)

**Interfaces:**
- Consumes: nothing from other workspace crates yet
- Produces: `IpAuthProvider` implementing `rustend_server::auth::AuthProvider`

- [ ] **Step 1: Add sumptureg-server to workspace Cargo.toml**

Edit `Cargo.toml`:

```toml
[workspace]
members = ["crates/sumptureg-core", "crates/sumptureg-server"]
resolver = "2"

[workspace.dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
sumptureg-core = { path = "crates/sumptureg-core" }
```

- [ ] **Step 2: Create sumptureg-server/Cargo.toml**

```toml
[package]
name = "sumptureg-server"
version = "0.1.0"
edition = "2024"

[dependencies]
sumptureg-core = { workspace = true }
rustend-server = { git = "https://github.com/hannes-hochreiner/rustend", branch = "main" }
rustend-core = { git = "https://github.com/hannes-hochreiner/rustend", branch = "main" }
axum = { version = "0.8", features = ["json"] }
sqlx = { version = "0.8", features = ["runtime-tokio-rustls", "postgres", "uuid", "chrono", "json", "migrate", "macros"] }
tokio = { version = "1", features = ["full"] }
serde = { workspace = true }
serde_json = { workspace = true }
toml = "0.8"
rust-embed = "8"
mime_guess = "2"
async-trait = "0.1"
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
uuid = { version = "1", features = ["v4"] }
tower-http = { version = "0.6", features = ["cors"] }

[dev-dependencies]
testcontainers = "0.27"
testcontainers-modules = { version = "0.15", features = ["postgres"] }
tokio = { version = "1", features = ["full"] }
tower = { version = "0.5", features = ["util"] }
```

- [ ] **Step 3: Create config.toml.example**

```toml
database_url = "postgres://sumptureg:secret@localhost/sumptureg"
bind_address = "0.0.0.0:3000"

[[users]]
name = "Hannes"
user_id = "aaaaaaaa-0000-0000-0000-000000000001"
[[users.devices]]
ip = "10.0.0.1"
client_id = "bbbbbbbb-0000-0000-0000-000000000001"
[[users.devices]]
ip = "10.0.0.2"
client_id = "bbbbbbbb-0000-0000-0000-000000000002"

[[users]]
name = "Partner"
user_id = "aaaaaaaa-0000-0000-0000-000000000002"
[[users.devices]]
ip = "10.0.0.3"
client_id = "bbbbbbbb-0000-0000-0000-000000000003"
[[users.devices]]
ip = "10.0.0.4"
client_id = "bbbbbbbb-0000-0000-0000-000000000004"
```

- [ ] **Step 4: Write auth unit tests**

Create `crates/sumptureg-server/src/auth.rs`:

```rust
use std::{collections::HashMap, net::IpAddr};
use async_trait::async_trait;
use rustend_core::{ClientId, UserId};
use rustend_server::auth::{AuthError, AuthInfo, AuthProvider};
use uuid::Uuid;
use crate::config::{Config, DeviceConfig, UserConfig};

pub struct IpAuthProvider {
    /// IP address → (ClientId, UserId)
    device_map: HashMap<IpAddr, (ClientId, UserId)>,
}

impl IpAuthProvider {
    pub fn from_config(config: &Config) -> Result<Self, String> {
        let mut device_map = HashMap::new();
        for user in &config.users {
            let user_id = Uuid::parse_str(&user.user_id)
                .map_err(|e| format!("invalid user_id for {}: {e}", user.name))?;
            let user_id = UserId(user_id);
            for device in &user.devices {
                let ip: IpAddr = device.ip.parse()
                    .map_err(|e| format!("invalid IP {} for {}: {e}", device.ip, user.name))?;
                let client_id = Uuid::parse_str(&device.client_id)
                    .map_err(|e| format!("invalid client_id for {}: {e}", user.name))?;
                device_map.insert(ip, (ClientId(client_id), user_id));
            }
        }
        Ok(Self { device_map })
    }
}

#[async_trait]
impl AuthProvider for IpAuthProvider {
    async fn authenticate(&self, ip: IpAddr) -> Result<AuthInfo, AuthError> {
        match self.device_map.get(&ip) {
            Some(&(client_id, user_id)) => Ok(AuthInfo {
                client_id,
                user_id,
                roles: vec!["writer".into()],
            }),
            None => Err(AuthError::Unauthenticated),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Config, DeviceConfig, UserConfig};

    fn make_config() -> Config {
        Config {
            database_url: "postgres://test".into(),
            bind_address: "0.0.0.0:3000".into(),
            users: vec![
                UserConfig {
                    name: "Alice".into(),
                    user_id: "aaaaaaaa-0000-0000-0000-000000000001".into(),
                    devices: vec![
                        DeviceConfig {
                            ip: "10.0.0.1".into(),
                            client_id: "bbbbbbbb-0000-0000-0000-000000000001".into(),
                        },
                    ],
                },
            ],
        }
    }

    #[tokio::test]
    async fn known_ip_returns_auth_info() {
        let provider = IpAuthProvider::from_config(&make_config()).unwrap();
        let ip: IpAddr = "10.0.0.1".parse().unwrap();
        let info = provider.authenticate(ip).await.unwrap();
        assert_eq!(
            info.user_id.0,
            Uuid::parse_str("aaaaaaaa-0000-0000-0000-000000000001").unwrap()
        );
        assert_eq!(
            info.client_id.0,
            Uuid::parse_str("bbbbbbbb-0000-0000-0000-000000000001").unwrap()
        );
        assert_eq!(info.roles, vec!["writer"]);
    }

    #[tokio::test]
    async fn unknown_ip_returns_unauthenticated() {
        let provider = IpAuthProvider::from_config(&make_config()).unwrap();
        let ip: IpAddr = "192.168.1.99".parse().unwrap();
        let result = provider.authenticate(ip).await;
        assert!(matches!(result, Err(AuthError::Unauthenticated)));
    }

    #[test]
    fn invalid_uuid_returns_error() {
        let mut config = make_config();
        config.users[0].user_id = "not-a-uuid".into();
        assert!(IpAuthProvider::from_config(&config).is_err());
    }
}
```

- [ ] **Step 5: Create config.rs**

```rust
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Config {
    pub database_url: String,
    pub bind_address: String,
    pub users: Vec<UserConfig>,
}

#[derive(Debug, Deserialize)]
pub struct UserConfig {
    pub name: String,
    pub user_id: String,
    pub devices: Vec<DeviceConfig>,
}

#[derive(Debug, Deserialize)]
pub struct DeviceConfig {
    pub ip: String,
    pub client_id: String,
}

impl Config {
    pub fn load(path: &str) -> Result<Self, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("cannot read {path}: {e}"))?;
        toml::from_str(&text).map_err(|e| format!("cannot parse {path}: {e}"))
    }
}
```

- [ ] **Step 6: Create skeleton main.rs**

```rust
mod auth;
mod config;
mod assets;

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
    sqlx::migrate!("./migrations").run(&pool).await
        .expect("sumptureg migrations failed");
    let store = rustend_server::ServerStore::new(pool, auth_provider);
    let app = axum::Router::new()
        .nest("/api", rustend_server::router(store))
        .fallback(assets::static_handler);
    let listener = tokio::net::TcpListener::bind(&config.bind_address)
        .await
        .expect("failed to bind");
    tracing::info!("listening on {}", config.bind_address);
    axum::serve(listener, app).await.expect("server error");
}
```

- [ ] **Step 7: Create placeholder assets.rs**

```rust
use axum::{http::StatusCode, response::IntoResponse};

pub async fn static_handler() -> impl IntoResponse {
    StatusCode::NOT_FOUND
}
```

- [ ] **Step 8: Run auth unit tests**

```bash
cargo test -p sumptureg-server auth
```

Expected:
```
test auth::tests::known_ip_returns_auth_info ... ok
test auth::tests::unknown_ip_returns_unauthenticated ... ok
test auth::tests::invalid_uuid_returns_error ... ok
test result: ok. 3 passed; 0 failed
```

- [ ] **Step 9: Commit**

```bash
git add Cargo.toml crates/sumptureg-server/
git commit -m "feat: add sumptureg-server skeleton with IP-based auth"
```

---

## Task 3: sumptureg-server — Category Seed Migration

**Files:**
- Create: `crates/sumptureg-server/migrations/004_seed_categories.sql`
- Modify: `crates/sumptureg-server/Cargo.toml` (dev-dependencies for integration tests)

**Interfaces:**
- Consumes: Rustend schema (migrations 001–003)
- Produces: 22 `category` revisions with deterministic UUIDs and a covering transaction

Note: Rustend's `run_migrations` applies its embedded migrations (versions 1–3). Our migrator applies version 4 from `crates/sumptureg-server/migrations/`. sqlx tracks all of these in the same `_sqlx_migrations` table using the version number as key.

- [ ] **Step 1: Write the integration test**

Create `crates/sumptureg-server/tests/integration.rs`:

```rust
use testcontainers::{ContainerAsync, runners::AsyncRunner};
use testcontainers_modules::postgres::Postgres;

async fn setup_db() -> (ContainerAsync<Postgres>, sqlx::PgPool) {
    let container = Postgres::default().start().await.unwrap();
    let host = container.get_host().await.unwrap();
    let port = container.get_host_port_ipv4(5432).await.unwrap();
    let url = format!("postgres://postgres:postgres@{host}:{port}/postgres");
    let pool = sqlx::PgPool::connect(&url).await.unwrap();
    rustend_server::run_migrations(&pool).await.unwrap();
    sqlx::migrate!("./migrations").run(&pool).await.unwrap();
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
    sqlx::migrate!("./migrations").run(&pool).await.unwrap();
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
```

- [ ] **Step 2: Run test to confirm it fails**

```bash
cargo test -p sumptureg-server --test integration seed_migration_creates_22_categories
```

Expected: FAIL — migration file missing.

- [ ] **Step 3: Create the migration SQL**

Create `crates/sumptureg-server/migrations/004_seed_categories.sql`:

```sql
-- System client for seeded data (nil UUID)
INSERT INTO clients (id, user_id, registered_at)
VALUES (
  '00000000-0000-0000-0000-000000000000',
  '00000000-0000-0000-0000-000000000000',
  '2026-01-01 00:00:00+00'
);

-- Category revisions (Root lineage: no revision_parents rows needed)
-- object_id = revision_id for root revisions
INSERT INTO revisions (id, object_id, object_type, deleted, data, created_at, created_by) VALUES
  ('c0000000-0000-0000-0000-000000000001','c0000000-0000-0000-0000-000000000001','category',FALSE,'{"name":"Books"}',            '2026-01-01 00:00:00+00','00000000-0000-0000-0000-000000000000'),
  ('c0000000-0000-0000-0000-000000000002','c0000000-0000-0000-0000-000000000002','category',FALSE,'{"name":"Cafeteria"}',         '2026-01-01 00:00:00+00','00000000-0000-0000-0000-000000000000'),
  ('c0000000-0000-0000-0000-000000000003','c0000000-0000-0000-0000-000000000003','category',FALSE,'{"name":"Cereal"}',            '2026-01-01 00:00:00+00','00000000-0000-0000-0000-000000000000'),
  ('c0000000-0000-0000-0000-000000000004','c0000000-0000-0000-0000-000000000004','category',FALSE,'{"name":"Cleaning supplies"}', '2026-01-01 00:00:00+00','00000000-0000-0000-0000-000000000000'),
  ('c0000000-0000-0000-0000-000000000005','c0000000-0000-0000-0000-000000000005','category',FALSE,'{"name":"Clothing"}',          '2026-01-01 00:00:00+00','00000000-0000-0000-0000-000000000000'),
  ('c0000000-0000-0000-0000-000000000006','c0000000-0000-0000-0000-000000000006','category',FALSE,'{"name":"Courses"}',           '2026-01-01 00:00:00+00','00000000-0000-0000-0000-000000000000'),
  ('c0000000-0000-0000-0000-000000000007','c0000000-0000-0000-0000-000000000007','category',FALSE,'{"name":"Dry cleaning"}',      '2026-01-01 00:00:00+00','00000000-0000-0000-0000-000000000000'),
  ('c0000000-0000-0000-0000-000000000008','c0000000-0000-0000-0000-000000000008','category',FALSE,'{"name":"Eating out"}',        '2026-01-01 00:00:00+00','00000000-0000-0000-0000-000000000000'),
  ('c0000000-0000-0000-0000-000000000009','c0000000-0000-0000-0000-000000000009','category',FALSE,'{"name":"Entertainment"}',     '2026-01-01 00:00:00+00','00000000-0000-0000-0000-000000000000'),
  ('c0000000-0000-0000-0000-00000000000a','c0000000-0000-0000-0000-00000000000a','category',FALSE,'{"name":"Fruit"}',             '2026-01-01 00:00:00+00','00000000-0000-0000-0000-000000000000'),
  ('c0000000-0000-0000-0000-00000000000b','c0000000-0000-0000-0000-00000000000b','category',FALSE,'{"name":"Gifts"}',             '2026-01-01 00:00:00+00','00000000-0000-0000-0000-000000000000'),
  ('c0000000-0000-0000-0000-00000000000c','c0000000-0000-0000-0000-00000000000c','category',FALSE,'{"name":"Health"}',            '2026-01-01 00:00:00+00','00000000-0000-0000-0000-000000000000'),
  ('c0000000-0000-0000-0000-00000000000d','c0000000-0000-0000-0000-00000000000d','category',FALSE,'{"name":"Home improvement"}',  '2026-01-01 00:00:00+00','00000000-0000-0000-0000-000000000000'),
  ('c0000000-0000-0000-0000-00000000000e','c0000000-0000-0000-0000-00000000000e','category',FALSE,'{"name":"Meat"}',              '2026-01-01 00:00:00+00','00000000-0000-0000-0000-000000000000'),
  ('c0000000-0000-0000-0000-00000000000f','c0000000-0000-0000-0000-00000000000f','category',FALSE,'{"name":"Personal care"}',     '2026-01-01 00:00:00+00','00000000-0000-0000-0000-000000000000'),
  ('c0000000-0000-0000-0000-000000000010','c0000000-0000-0000-0000-000000000010','category',FALSE,'{"name":"Postage"}',           '2026-01-01 00:00:00+00','00000000-0000-0000-0000-000000000000'),
  ('c0000000-0000-0000-0000-000000000011','c0000000-0000-0000-0000-000000000011','category',FALSE,'{"name":"Restaurants"}',       '2026-01-01 00:00:00+00','00000000-0000-0000-0000-000000000000'),
  ('c0000000-0000-0000-0000-000000000012','c0000000-0000-0000-0000-000000000012','category',FALSE,'{"name":"Sports"}',            '2026-01-01 00:00:00+00','00000000-0000-0000-0000-000000000000'),
  ('c0000000-0000-0000-0000-000000000013','c0000000-0000-0000-0000-000000000013','category',FALSE,'{"name":"Stationary"}',        '2026-01-01 00:00:00+00','00000000-0000-0000-0000-000000000000'),
  ('c0000000-0000-0000-0000-000000000014','c0000000-0000-0000-0000-000000000014','category',FALSE,'{"name":"Transport"}',         '2026-01-01 00:00:00+00','00000000-0000-0000-0000-000000000000'),
  ('c0000000-0000-0000-0000-000000000015','c0000000-0000-0000-0000-000000000015','category',FALSE,'{"name":"Vegetables"}',        '2026-01-01 00:00:00+00','00000000-0000-0000-0000-000000000000'),
  ('c0000000-0000-0000-0000-000000000016','c0000000-0000-0000-0000-000000000016','category',FALSE,'{"name":"Yoghurt"}',           '2026-01-01 00:00:00+00','00000000-0000-0000-0000-000000000000');

-- Object heads (one per category, revision_id = object_id for root revisions)
INSERT INTO object_heads (object_id, revision_id) VALUES
  ('c0000000-0000-0000-0000-000000000001','c0000000-0000-0000-0000-000000000001'),
  ('c0000000-0000-0000-0000-000000000002','c0000000-0000-0000-0000-000000000002'),
  ('c0000000-0000-0000-0000-000000000003','c0000000-0000-0000-0000-000000000003'),
  ('c0000000-0000-0000-0000-000000000004','c0000000-0000-0000-0000-000000000004'),
  ('c0000000-0000-0000-0000-000000000005','c0000000-0000-0000-0000-000000000005'),
  ('c0000000-0000-0000-0000-000000000006','c0000000-0000-0000-0000-000000000006'),
  ('c0000000-0000-0000-0000-000000000007','c0000000-0000-0000-0000-000000000007'),
  ('c0000000-0000-0000-0000-000000000008','c0000000-0000-0000-0000-000000000008'),
  ('c0000000-0000-0000-0000-000000000009','c0000000-0000-0000-0000-000000000009'),
  ('c0000000-0000-0000-0000-00000000000a','c0000000-0000-0000-0000-00000000000a'),
  ('c0000000-0000-0000-0000-00000000000b','c0000000-0000-0000-0000-00000000000b'),
  ('c0000000-0000-0000-0000-00000000000c','c0000000-0000-0000-0000-00000000000c'),
  ('c0000000-0000-0000-0000-00000000000d','c0000000-0000-0000-0000-00000000000d'),
  ('c0000000-0000-0000-0000-00000000000e','c0000000-0000-0000-0000-00000000000e'),
  ('c0000000-0000-0000-0000-00000000000f','c0000000-0000-0000-0000-00000000000f'),
  ('c0000000-0000-0000-0000-000000000010','c0000000-0000-0000-0000-000000000010'),
  ('c0000000-0000-0000-0000-000000000011','c0000000-0000-0000-0000-000000000011'),
  ('c0000000-0000-0000-0000-000000000012','c0000000-0000-0000-0000-000000000012'),
  ('c0000000-0000-0000-0000-000000000013','c0000000-0000-0000-0000-000000000013'),
  ('c0000000-0000-0000-0000-000000000014','c0000000-0000-0000-0000-000000000014'),
  ('c0000000-0000-0000-0000-000000000015','c0000000-0000-0000-0000-000000000015'),
  ('c0000000-0000-0000-0000-000000000016','c0000000-0000-0000-0000-000000000016');

-- Seed transaction + revision links (allows clients to pull categories via the since cursor)
WITH seed_tx AS (
  INSERT INTO transactions (client_id, created_at)
  VALUES ('00000000-0000-0000-0000-000000000000', '2026-01-01 00:00:00+00')
  RETURNING id
)
INSERT INTO transaction_revisions (transaction_id, revision_id)
SELECT seed_tx.id, r.id
FROM seed_tx,
     (VALUES
       ('c0000000-0000-0000-0000-000000000001'::uuid),
       ('c0000000-0000-0000-0000-000000000002'::uuid),
       ('c0000000-0000-0000-0000-000000000003'::uuid),
       ('c0000000-0000-0000-0000-000000000004'::uuid),
       ('c0000000-0000-0000-0000-000000000005'::uuid),
       ('c0000000-0000-0000-0000-000000000006'::uuid),
       ('c0000000-0000-0000-0000-000000000007'::uuid),
       ('c0000000-0000-0000-0000-000000000008'::uuid),
       ('c0000000-0000-0000-0000-000000000009'::uuid),
       ('c0000000-0000-0000-0000-00000000000a'::uuid),
       ('c0000000-0000-0000-0000-00000000000b'::uuid),
       ('c0000000-0000-0000-0000-00000000000c'::uuid),
       ('c0000000-0000-0000-0000-00000000000d'::uuid),
       ('c0000000-0000-0000-0000-00000000000e'::uuid),
       ('c0000000-0000-0000-0000-00000000000f'::uuid),
       ('c0000000-0000-0000-0000-000000000010'::uuid),
       ('c0000000-0000-0000-0000-000000000011'::uuid),
       ('c0000000-0000-0000-0000-000000000012'::uuid),
       ('c0000000-0000-0000-0000-000000000013'::uuid),
       ('c0000000-0000-0000-0000-000000000014'::uuid),
       ('c0000000-0000-0000-0000-000000000015'::uuid),
       ('c0000000-0000-0000-0000-000000000016'::uuid)
     ) AS r(id);
```

- [ ] **Step 4: Run integration tests**

```bash
cargo test -p sumptureg-server --test integration
```

Expected:
```
test seed_migration_creates_22_categories ... ok
test seed_migration_is_idempotent ... ok
test categories_are_in_a_transaction ... ok
test result: ok. 3 passed; 0 failed
```

- [ ] **Step 5: Commit**

```bash
git add crates/sumptureg-server/migrations/ crates/sumptureg-server/tests/
git commit -m "feat: add category seed migration with testcontainer integration tests"
```

---

## Task 4: sumptureg-server — Frontend Asset Serving + Auth Integration Test

**Files:**
- Modify: `crates/sumptureg-server/src/assets.rs` (full rust-embed implementation)
- Modify: `crates/sumptureg-server/tests/integration.rs` (add /api/whoami auth tests)

**Interfaces:**
- Produces: working Axum server that returns 200 for known IPs on `/api/whoami`, 401 for unknown IPs

- [ ] **Step 1: Write auth integration tests**

Add to `crates/sumptureg-server/tests/integration.rs`:

```rust
use axum::http::{Request, StatusCode};
use axum::body::Body;
use tower::ServiceExt;
use std::net::SocketAddr;

async fn build_app(pool: sqlx::PgPool) -> axum::Router {
    use sumptureg_server::{auth::IpAuthProvider, config::{Config, DeviceConfig, UserConfig}};

    let config = Config {
        database_url: String::new(),
        bind_address: String::new(),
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
```

- [ ] **Step 2: Run to confirm tests fail**

```bash
cargo test -p sumptureg-server --test integration whoami
```

Expected: compile error — `sumptureg_server::auth` and `assets` not pub.

- [ ] **Step 3: Make auth and assets pub in lib.rs**

Create `crates/sumptureg-server/src/lib.rs`:

```rust
pub mod auth;
pub mod config;
pub mod assets;
```

- [ ] **Step 4: Implement full assets.rs with rust-embed**

```rust
use axum::{
    http::{header, StatusCode, Uri},
    response::{IntoResponse, Response},
};
use rust_embed::RustEmbed;

#[derive(RustEmbed)]
#[folder = "../sumptureg-app/dist/"]
struct Assets;

pub async fn static_handler(uri: Uri) -> impl IntoResponse {
    let path = uri.path().trim_start_matches('/');
    let path = if path.is_empty() { "index.html" } else { path };
    serve_asset(path).await
}

async fn serve_asset(path: &str) -> Response {
    match Assets::get(path) {
        Some(content) => {
            let mime = mime_guess::from_path(path).first_or_octet_stream();
            ([(header::CONTENT_TYPE, mime.as_ref().to_string())], content.data).into_response()
        }
        None => match Assets::get("index.html") {
            Some(content) => (
                StatusCode::OK,
                [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
                content.data,
            )
                .into_response(),
            None => StatusCode::NOT_FOUND.into_response(),
        },
    }
}
```

Note: `../sumptureg-app/dist/` is relative to the server's `Cargo.toml` location. This directory is created when Trunk builds the frontend. For tests to compile before the frontend is built, create an empty placeholder:

```bash
mkdir -p crates/sumptureg-app/dist
touch crates/sumptureg-app/dist/.gitkeep
```

- [ ] **Step 5: Run all integration tests**

```bash
cargo test -p sumptureg-server --test integration
```

Expected: all 5 tests pass.

- [ ] **Step 6: Commit**

```bash
git add crates/sumptureg-server/src/ crates/sumptureg-app/dist/
git commit -m "feat: add frontend asset serving and auth integration tests"
```

---

## Task 5: sumptureg-app — Scaffold, Repository Init & Routing Shell

**Files:**
- Create: `crates/sumptureg-app/Cargo.toml`
- Create: `crates/sumptureg-app/Trunk.toml`
- Create: `crates/sumptureg-app/index.html`
- Create: `crates/sumptureg-app/src/main.rs`
- Create: `crates/sumptureg-app/src/repository.rs`
- Create: `crates/sumptureg-app/src/app.rs`
- Create: `crates/sumptureg-app/src/pages/mod.rs`
- Create: `crates/sumptureg-app/src/pages/entry.rs` (stub)
- Create: `crates/sumptureg-app/src/pages/summary.rs` (stub)
- Create: `crates/sumptureg-app/src/pages/categories.rs` (stub)
- Create: `crates/sumptureg-app/src/pages/conflicts.rs` (stub)
- Create: `crates/sumptureg-app/src/components/mod.rs`
- Create: `crates/sumptureg-app/src/components/status_indicator.rs`

**Interfaces:**
- Produces: compilable WASM app that mounts a routing shell with four page stubs

- [ ] **Step 1: Add sumptureg-app to workspace Cargo.toml**

Edit `Cargo.toml`:

```toml
[workspace]
members = ["crates/sumptureg-core", "crates/sumptureg-server", "crates/sumptureg-app"]
resolver = "2"

[workspace.dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
sumptureg-core = { path = "crates/sumptureg-core" }
```

- [ ] **Step 2: Create sumptureg-app/Cargo.toml**

```toml
[package]
name = "sumptureg-app"
version = "0.1.0"
edition = "2024"

[lib]
crate-type = ["cdylib", "rlib"]

[dependencies]
sumptureg-core = { workspace = true }
rustend-client = { git = "https://github.com/hannes-hochreiner/rustend", branch = "main" }
rustend-core = { git = "https://github.com/hannes-hochreiner/rustend", branch = "main" }
leptos = { version = "0.8", features = ["csr"] }
leptos_router = { version = "0.8", features = ["browser"] }
wasm-bindgen = "0.2"
wasm-bindgen-futures = "0.4"
js-sys = "0.3"
web-sys = { version = "0.3", features = ["Window", "EventTarget", "Event"] }
serde = { workspace = true }
serde_json = { workspace = true }
uuid = { version = "1", features = ["v4", "serde", "js"] }
chrono = { version = "0.4", features = ["serde"] }
gloo-net = { version = "0.7", features = ["http", "json"] }

[dev-dependencies]
wasm-bindgen-test = "0.3"
```

- [ ] **Step 3: Create Trunk.toml**

```toml
[build]
target = "index.html"

[[proxy]]
rewrite = "/api/"
backend = "http://127.0.0.1:3000/"
```

- [ ] **Step 4: Create index.html**

```html
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0" />
    <title>SumptuReg</title>
    <link rel="manifest" href="/manifest.json" />
</head>
<body>
    <script type="module" data-trunk src="src/main.rs"></script>
</body>
</html>
```

- [ ] **Step 5: Create repository.rs**

```rust
use rustend_client::{IndexSchema, Repository};

pub fn make_schema() -> IndexSchema {
    IndexSchema::new()
        .version(1)
        .add("expenses_by_date", "expense", "date")
        .add("expenses_by_category", "expense", "category_id")
        .add("categories_by_name", "category", "name")
}

pub async fn open_repository() -> Result<Repository, rustend_client::error::RustendClientError> {
    let schema = make_schema();
    Repository::open("sumptureg", schema, "/api").await
}
```

- [ ] **Step 6: Create page stubs**

`crates/sumptureg-app/src/pages/mod.rs`:
```rust
pub mod entry;
pub mod summary;
pub mod categories;
pub mod conflicts;
```

`crates/sumptureg-app/src/pages/entry.rs`:
```rust
use leptos::prelude::*;

#[component]
pub fn Entry() -> impl IntoView {
    view! { <p>"Entry form (TODO)"</p> }
}
```

`crates/sumptureg-app/src/pages/summary.rs`:
```rust
use leptos::prelude::*;

#[component]
pub fn Summary() -> impl IntoView {
    view! { <p>"Monthly summary (TODO)"</p> }
}
```

`crates/sumptureg-app/src/pages/categories.rs`:
```rust
use leptos::prelude::*;

#[component]
pub fn Categories() -> impl IntoView {
    view! { <p>"Category management (TODO)"</p> }
}
```

`crates/sumptureg-app/src/pages/conflicts.rs`:
```rust
use leptos::prelude::*;

#[component]
pub fn Conflicts() -> impl IntoView {
    view! { <p>"Conflict resolution (TODO)"</p> }
}
```

- [ ] **Step 7: Create status_indicator.rs**

`crates/sumptureg-app/src/components/mod.rs`:
```rust
pub mod status_indicator;
```

`crates/sumptureg-app/src/components/status_indicator.rs`:
```rust
use leptos::prelude::*;

#[derive(Clone, PartialEq)]
pub enum SyncStatus {
    Idle,
    Pending(u32),  // number of local pending changes
    Syncing,
    Error(String),
}

#[component]
pub fn StatusIndicator(status: ReadSignal<SyncStatus>) -> impl IntoView {
    let label = move || match status.get() {
        SyncStatus::Idle        => "✓ Synced".to_string(),
        SyncStatus::Pending(n)  => format!("↑ {n} pending"),
        SyncStatus::Syncing     => "⟳ Syncing…".to_string(),
        SyncStatus::Error(msg)  => format!("✗ {msg}"),
    };
    view! { <span class="sync-status">{label}</span> }
}
```

- [ ] **Step 8: Create app.rs**

```rust
use leptos::prelude::*;
use leptos_router::{
    components::{Route, Router, Routes, A},
    path,
};
use crate::{
    components::status_indicator::{StatusIndicator, SyncStatus},
    pages::{categories::Categories, conflicts::Conflicts, entry::Entry, summary::Summary},
};

#[component]
pub fn App() -> impl IntoView {
    let (sync_status, set_sync_status) = signal(SyncStatus::Idle);
    provide_context(set_sync_status);

    view! {
        <Router>
            <nav class="bottom-nav">
                <A href="/">"Entry"</A>
                <A href="/summary">"Summary"</A>
                <A href="/conflicts">"Conflicts"</A>
                <StatusIndicator status=sync_status />
            </nav>
            <main>
                <Routes fallback=|| view! { <p>"Not found"</p> }>
                    <Route path=path!("/") view=Entry />
                    <Route path=path!("/summary") view=Summary />
                    <Route path=path!("/categories") view=Categories />
                    <Route path=path!("/conflicts") view=Conflicts />
                </Routes>
            </main>
        </Router>
    }
}
```

- [ ] **Step 9: Create main.rs**

```rust
mod app;
mod components;
mod pages;
mod repository;
mod sync;

use leptos::prelude::*;
use app::App;

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}
```

Add `console_error_panic_hook = "0.1"` to `[dependencies]` in `Cargo.toml`.

Create `crates/sumptureg-app/src/sync.rs` as an empty placeholder:
```rust
// Sync logic implemented in Task 7
```

- [ ] **Step 10: Verify the app compiles to WASM**

```bash
cd crates/sumptureg-app && trunk build
```

Expected: `dist/` directory created with `index.html`, `.wasm`, `.js` files.

- [ ] **Step 11: Commit**

```bash
git add crates/sumptureg-app/ Cargo.toml
git commit -m "feat: add sumptureg-app scaffold with routing shell and page stubs"
```

---

## Task 6: sumptureg-app — Sync Logic

**Files:**
- Modify: `crates/sumptureg-app/src/sync.rs`
- Modify: `crates/sumptureg-app/src/main.rs` (wire up repository + sync on open)

**Interfaces:**
- Consumes: `Repository` from `repository.rs`
- Produces: `trigger_sync(repo, set_status)` async fn; `register_online_listener(repo, set_status)` fn

- [ ] **Step 1: Write unit tests for date range helpers**

Add to `sync.rs`:

```rust
use chrono::{Datelike, NaiveDate, Utc};
use rustend_core::{CreatedAtFilter, FilterCondition, FilterOperator, PullRequest};

/// Returns the first day of the month N months ago as "YYYY-MM-DD".
pub fn months_ago_start(n: u32) -> String {
    let today = Utc::now().date_naive();
    let mut year = today.year();
    let mut month = today.month() as i32 - n as i32;
    while month <= 0 {
        month += 12;
        year -= 1;
    }
    NaiveDate::from_ymd_opt(year, month as u32, 1)
        .unwrap()
        .format("%Y-%m-%d")
        .to_string()
}

/// Returns the last day of the given "YYYY-MM" month as "YYYY-MM-DD".
pub fn month_end(year: i32, month: u32) -> String {
    let next_month_start = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1).unwrap()
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1).unwrap()
    };
    let last_day = next_month_start.pred_opt().unwrap();
    last_day.format("%Y-%m-%d").to_string()
}

/// PullRequest for initial sync: all objects from the last 3 months.
pub fn initial_pull_request() -> PullRequest {
    let since = months_ago_start(3);
    PullRequest {
        since: None,
        object_types: Some(vec!["expense".into(), "category".into()]),
        created_at: Some(vec![CreatedAtFilter::Gte(
            chrono::DateTime::parse_from_rfc3339(&format!("{since}T00:00:00Z"))
                .unwrap()
                .with_timezone(&chrono::Utc),
        )]),
        filter: None,
    }
}

/// PullRequest for a specific historical month (date filter on expense content).
pub fn historical_pull_request(year: i32, month: u32) -> PullRequest {
    let start = format!("{year}-{month:02}-01");
    let end = month_end(year, month);
    PullRequest {
        since: None,
        object_types: Some(vec!["expense".into()]),
        created_at: None,
        filter: Some(vec![vec![
            FilterCondition {
                path: "date".into(),
                operator: FilterOperator::Gte(serde_json::json!(start)),
            },
            FilterCondition {
                path: "date".into(),
                operator: FilterOperator::Lte(serde_json::json!(end)),
            },
        ]]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn month_end_january() {
        assert_eq!(month_end(2026, 1), "2026-01-31");
    }

    #[test]
    fn month_end_february_non_leap() {
        assert_eq!(month_end(2026, 2), "2026-02-28");
    }

    #[test]
    fn month_end_february_leap() {
        assert_eq!(month_end(2024, 2), "2024-02-29");
    }

    #[test]
    fn month_end_december() {
        assert_eq!(month_end(2026, 12), "2026-12-31");
    }

    #[test]
    fn historical_pull_has_date_filter() {
        let req = historical_pull_request(2025, 3);
        assert!(req.since.is_none());
        assert_eq!(req.object_types.as_deref(), Some(&["expense".to_string()][..]));
        let filter = req.filter.unwrap();
        assert_eq!(filter[0].len(), 2);
        assert!(matches!(filter[0][0].operator, FilterOperator::Gte(_)));
        assert!(matches!(filter[0][1].operator, FilterOperator::Lte(_)));
    }

    #[test]
    fn initial_pull_covers_both_types() {
        let req = initial_pull_request();
        let types = req.object_types.unwrap();
        assert!(types.contains(&"expense".to_string()));
        assert!(types.contains(&"category".to_string()));
    }
}
```

- [ ] **Step 2: Run tests to verify they pass**

```bash
cargo test -p sumptureg-app sync
```

Expected: all 6 tests pass.

- [ ] **Step 3: Add sync execution and online listener**

Append to `sync.rs`:

```rust
use std::rc::Rc;
use rustend_client::Repository;
use wasm_bindgen::{closure::Closure, JsCast};

pub async fn trigger_sync(repo: Rc<Repository>) -> Result<rustend_client::types::SyncResult, String> {
    let pull_req = initial_pull_request();
    repo.sync("/api", pull_req)
        .await
        .map_err(|e| format!("{e:?}"))
}

pub fn register_online_listener(repo: Rc<Repository>, on_sync: impl Fn() + 'static) {
    let window = web_sys::window().expect("no window");
    let closure = Closure::<dyn Fn()>::new(move || {
        let repo = repo.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let _ = trigger_sync(repo).await;
        });
        on_sync();
    });
    window
        .add_event_listener_with_callback("online", closure.as_ref().unchecked_ref())
        .expect("failed to add online listener");
    closure.forget();
}
```

- [ ] **Step 4: Wire repository + sync into main.rs**

```rust
mod app;
mod components;
mod pages;
mod repository;
mod sync;

use std::rc::Rc;
use leptos::prelude::*;
use wasm_bindgen_futures::spawn_local;
use app::App;

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(move || {
        // Repository is opened async after mount; provided via context signal
        let repo_signal: RwSignal<Option<Rc<rustend_client::Repository>>> = RwSignal::new(None);
        provide_context(repo_signal);

        spawn_local(async move {
            match repository::open_repository().await {
                Ok(repo) => {
                    let repo = Rc::new(repo);
                    repo_signal.set(Some(repo.clone()));
                    // Initial sync on open
                    let _ = sync::trigger_sync(repo.clone()).await;
                    // Register listener for reconnects
                    sync::register_online_listener(repo, move || {});
                }
                Err(e) => {
                    leptos::logging::error!("Failed to open repository: {:?}", e);
                }
            }
        });

        view! { <App /> }
    });
}
```

- [ ] **Step 5: Verify WASM build**

```bash
cd crates/sumptureg-app && trunk build
```

Expected: builds without errors.

- [ ] **Step 6: Commit**

```bash
git add crates/sumptureg-app/src/sync.rs crates/sumptureg-app/src/main.rs
git commit -m "feat: add sync logic with date range helpers and online listener"
```

---

## Task 7: sumptureg-app — Expense Entry Form

**Files:**
- Modify: `crates/sumptureg-app/src/pages/entry.rs`

**Interfaces:**
- Consumes: `RwSignal<Option<Rc<Repository>>>` from context; `sumptureg_core::Expense`
- Produces: expense saved to Repository on form submit

- [ ] **Step 1: Implement entry.rs**

```rust
use std::rc::Rc;
use leptos::prelude::*;
use sumptureg_core::{Category, Expense};
use rustend_client::{Repository, types::IndexRange};
use rustend_core::ObjectId;
use wasm_bindgen_futures::spawn_local;

#[component]
pub fn Entry() -> impl IntoView {
    let repo_signal = use_context::<RwSignal<Option<Rc<Repository>>>>()
        .expect("repository context");

    // Form state
    let (amount, set_amount)           = signal(String::new());
    let (currency, set_currency)       = signal("EUR".to_string());
    let (date, set_date)               = signal(today_str());
    let (category_id, set_category_id) = signal(String::new());
    let (error_msg, set_error_msg)     = signal(Option::<String>::None);
    let (saved, set_saved)             = signal(false);

    // Load categories from IndexedDB
    let categories = Resource::new(
        move || repo_signal.get(),
        |repo| async move {
            let Some(repo) = repo else { return vec![] };
            repo.query_by_index::<Category>("categories_by_name", IndexRange::All)
                .await
                .unwrap_or_default()
                .into_iter()
                .map(|v| (v.object_id, v.content))
                .filter_map(|(id, c)| {
                    if let rustend_client::types::VersionContent::Active(cat) = c {
                        Some((id, cat.name))
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>()
        },
    );

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let repo = repo_signal.get_untracked();
        let Some(repo) = repo else { return };

        let amount_val: f64 = match amount.get_untracked().trim().parse() {
            Ok(v) if v > 0.0 => v,
            _ => { set_error_msg.set(Some("Enter a valid positive amount.".into())); return; }
        };
        let cat_id = category_id.get_untracked();
        if cat_id.is_empty() {
            set_error_msg.set(Some("Select a category.".into()));
            return;
        }

        let expense = Expense {
            amount: amount_val,
            currency: currency.get_untracked(),
            date: date.get_untracked(),
            category_id: cat_id,
        };

        set_error_msg.set(None);

        spawn_local(async move {
            match repo.save("expense", &expense).await {
                Ok(_) => {
                    // Reset: amount and category clear; date and currency persist
                    set_amount.set(String::new());
                    set_category_id.set(String::new());
                    set_saved.set(true);
                    // Brief confirmation flash
                    gloo_timers::future::TimeoutFuture::new(1500).await;
                    set_saved.set(false);
                }
                Err(e) => set_error_msg.set(Some(format!("Save failed: {e:?}"))),
            }
        });
    };

    view! {
        <div class="entry-form">
            <h1>"Log Expense"</h1>
            {move || error_msg.get().map(|msg| view! { <p class="error">{msg}</p> })}
            {move || saved.get().then(|| view! { <p class="saved">"Saved!"</p> })}
            <form on:submit=on_submit>
                <label>
                    "Amount"
                    <input
                        type="number"
                        step="0.01"
                        min="0.01"
                        placeholder="0.00"
                        prop:value=amount
                        on:input=move |ev| set_amount.set(event_target_value(&ev))
                        required
                    />
                </label>
                <label>
                    "Currency"
                    <select
                        prop:value=currency
                        on:change=move |ev| set_currency.set(event_target_value(&ev))
                    >
                        <option value="EUR">"EUR"</option>
                        <option value="USD">"USD"</option>
                        <option value="GBP">"GBP"</option>
                        <option value="CHF">"CHF"</option>
                        <option value="JPY">"JPY"</option>
                    </select>
                </label>
                <label>
                    "Date"
                    <input
                        type="date"
                        prop:value=date
                        on:change=move |ev| set_date.set(event_target_value(&ev))
                        required
                    />
                </label>
                <label>
                    "Category"
                    <Suspense fallback=|| view! { <select disabled><option>"Loading…"</option></select> }>
                        {move || {
                            let cats = categories.get().unwrap_or_default();
                            if cats.is_empty() {
                                view! {
                                    <p class="notice">"Sync required to load categories."</p>
                                }.into_any()
                            } else {
                                view! {
                                    <select
                                        prop:value=category_id
                                        on:change=move |ev| set_category_id.set(event_target_value(&ev))
                                        required
                                    >
                                        <option value="">"— select —"</option>
                                        {cats.into_iter().map(|(id, name)| {
                                            let id_str = id.0.to_string();
                                            view! { <option value=id_str.clone()>{name}</option> }
                                        }).collect::<Vec<_>>()}
                                    </select>
                                }.into_any()
                            }
                        }}
                    </Suspense>
                </label>
                <button type="submit">"Save"</button>
            </form>
            <p><a href="/categories">"+ New category"</a></p>
        </div>
    }
}

fn today_str() -> String {
    chrono::Utc::now().format("%Y-%m-%d").to_string()
}
```

Add to `Cargo.toml` dependencies: `gloo-timers = { version = "0.3", features = ["futures"] }`

- [ ] **Step 2: Build and manually test**

```bash
cd crates/sumptureg-app && trunk serve
```

Open browser at `http://localhost:8080`. Verify:
- Form renders with amount, currency (EUR default), date (today), category selector
- With no backend: "Sync required to load categories" shows
- With backend running: categories appear in dropdown

- [ ] **Step 3: Commit**

```bash
git add crates/sumptureg-app/src/pages/entry.rs crates/sumptureg-app/Cargo.toml
git commit -m "feat: implement expense entry form"
```

---

## Task 8: sumptureg-app — Monthly Summary

**Files:**
- Modify: `crates/sumptureg-app/src/pages/summary.rs`
- Modify: `crates/sumptureg-app/src/sync.rs` (export `historical_pull_request` + trigger)

**Interfaces:**
- Consumes: `Repository`, `historical_pull_request(year, month)` from `sync`
- Produces: grouped monthly view by currency then category

- [ ] **Step 1: Implement summary.rs**

```rust
use std::rc::Rc;
use std::collections::HashMap;
use leptos::prelude::*;
use rustend_client::{Repository, types::IndexRange};
use sumptureg_core::{Category, Expense};
use rustend_core::ObjectId;
use wasm_bindgen_futures::spawn_local;
use chrono::{Datelike, Utc};

fn three_months_ago() -> (i32, u32) {
    let today = Utc::now().date_naive();
    let mut year = today.year();
    let mut month = today.month() as i32 - 3;
    while month <= 0 { month += 12; year -= 1; }
    (year, month as u32)
}

#[component]
pub fn Summary() -> impl IntoView {
    let repo_signal = use_context::<RwSignal<Option<Rc<Repository>>>>()
        .expect("repository context");

    let today = Utc::now().date_naive();
    let (view_year, set_view_year)   = signal(today.year());
    let (view_month, set_view_month) = signal(today.month());

    let go_prev = move |_| {
        let (y, m) = (view_year.get_untracked(), view_month.get_untracked());
        if m == 1 { set_view_year.set(y - 1); set_view_month.set(12); }
        else       { set_view_month.set(m - 1); }
    };
    let go_next = move |_| {
        let (y, m) = (view_year.get_untracked(), view_month.get_untracked());
        if m == 12 { set_view_year.set(y + 1); set_view_month.set(1); }
        else        { set_view_month.set(m + 1); }
    };

    // When navigating to a month older than 3 months, trigger a historical fetch
    let fetch_if_old = move || {
        let (y, m) = (view_year.get(), view_month.get());
        let (cutoff_y, cutoff_m) = three_months_ago();
        let is_old = (y, m) < (cutoff_y, cutoff_m);
        if is_old {
            if let Some(repo) = repo_signal.get_untracked() {
                let pull = crate::sync::historical_pull_request(y, m as u32);
                spawn_local(async move { let _ = repo.sync("/api", pull).await; });
            }
        }
    };

    // Load expenses for the viewed month from IndexedDB
    let expenses = Resource::new(
        move || (view_year.get(), view_month.get(), repo_signal.get()),
        |(year, month, repo)| async move {
            let Some(repo) = repo else { return vec![] };
            let start = format!("{year}-{month:02}-01");
            let end   = crate::sync::month_end(year, month);
            repo.query_by_index::<Expense>(
                "expenses_by_date",
                rustend_client::types::IndexRange::Bounds {
                    lower: serde_json::json!(start),
                    lower_inclusive: true,
                    upper: serde_json::json!(end),
                    upper_inclusive: true,
                },
            )
            .await
            .unwrap_or_default()
        },
    );

    // Load categories for name lookup
    let categories = Resource::new(
        move || repo_signal.get(),
        |repo| async move {
            let Some(repo) = repo else { return HashMap::new() };
            repo.query_by_index::<Category>("categories_by_name", IndexRange::All)
                .await
                .unwrap_or_default()
                .into_iter()
                .filter_map(|v| {
                    if let rustend_client::types::VersionContent::Active(cat) = v.content {
                        Some((v.object_id.0.to_string(), cat.name))
                    } else { None }
                })
                .collect::<HashMap<_, _>>()
        },
    );

    view! {
        <div class="summary">
            <div class="month-nav">
                <button on:click=go_prev>"◀"</button>
                <h2>{move || format!("{}-{:02}", view_year.get(), view_month.get())}</h2>
                <button on:click=go_next>"▶"</button>
            </div>
            {move || { fetch_if_old(); () }}
            <Suspense fallback=|| view! { <p>"Loading…"</p> }>
                {move || {
                    let exps = expenses.get().unwrap_or_default();
                    let cats = categories.get().unwrap_or_default();

                    // Group: currency → category_name → total
                    let mut by_currency: HashMap<String, HashMap<String, f64>> = HashMap::new();
                    for v in &exps {
                        if let rustend_client::types::VersionContent::Active(exp) = &v.content {
                            let cat_name = cats.get(&exp.category_id)
                                .cloned()
                                .unwrap_or_else(|| exp.category_id.clone());
                            *by_currency
                                .entry(exp.currency.clone())
                                .or_default()
                                .entry(cat_name)
                                .or_default() += exp.amount;
                        }
                    }

                    if by_currency.is_empty() {
                        return view! { <p>"No expenses this month."</p> }.into_any();
                    }

                    let mut currencies: Vec<_> = by_currency.into_iter().collect();
                    currencies.sort_by_key(|(c, _)| c.clone());

                    view! {
                        <div class="currency-sections">
                            {currencies.into_iter().map(|(currency, cat_totals)| {
                                let mut rows: Vec<_> = cat_totals.into_iter().collect();
                                rows.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
                                let total: f64 = rows.iter().map(|(_, v)| v).sum();
                                view! {
                                    <section>
                                        <h3>{currency.clone()}</h3>
                                        <table>
                                            {rows.into_iter().map(|(cat, amt)| view! {
                                                <tr>
                                                    <td>{cat}</td>
                                                    <td class="amount">{format!("{:.2}", amt)}" "{currency.clone()}</td>
                                                </tr>
                                            }).collect::<Vec<_>>()}
                                            <tr class="total">
                                                <td>"Total"</td>
                                                <td class="amount">{format!("{:.2}", total)}" "{currency.clone()}</td>
                                            </tr>
                                        </table>
                                    </section>
                                }
                            }).collect::<Vec<_>>()}
                        </div>
                    }.into_any()
                }}
            </Suspense>
        </div>
    }
}
```

- [ ] **Step 2: Build and manually test navigation**

```bash
cd crates/sumptureg-app && trunk serve
```

Navigate to Summary. Verify month navigation with ◀ ▶. Add test expenses via Entry and confirm they appear grouped in Summary.

- [ ] **Step 3: Commit**

```bash
git add crates/sumptureg-app/src/pages/summary.rs
git commit -m "feat: implement monthly summary view with currency grouping"
```

---

## Task 9: sumptureg-app — Category Management

**Files:**
- Modify: `crates/sumptureg-app/src/pages/categories.rs`

- [ ] **Step 1: Implement categories.rs**

```rust
use std::rc::Rc;
use leptos::prelude::*;
use sumptureg_core::Category;
use rustend_client::{Repository, types::IndexRange};
use wasm_bindgen_futures::spawn_local;

#[component]
pub fn Categories() -> impl IntoView {
    let repo_signal = use_context::<RwSignal<Option<Rc<Repository>>>>()
        .expect("repository context");

    let (new_name, set_new_name) = signal(String::new());
    let (error_msg, set_error_msg) = signal(Option::<String>::None);
    let (saved, set_saved) = signal(false);
    let refresh_counter = RwSignal::new(0u32);

    let categories = Resource::new(
        move || (repo_signal.get(), refresh_counter.get()),
        |(repo, _)| async move {
            let Some(repo) = repo else { return vec![] };
            let mut cats: Vec<String> = repo
                .query_by_index::<Category>("categories_by_name", IndexRange::All)
                .await
                .unwrap_or_default()
                .into_iter()
                .filter_map(|v| {
                    if let rustend_client::types::VersionContent::Active(c) = v.content {
                        Some(c.name)
                    } else { None }
                })
                .collect();
            cats.sort();
            cats
        },
    );

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let name = new_name.get_untracked().trim().to_string();
        if name.is_empty() {
            set_error_msg.set(Some("Name cannot be empty.".into()));
            return;
        }
        let repo = repo_signal.get_untracked();
        let Some(repo) = repo else { return };
        let category = Category { name: name.clone() };
        set_error_msg.set(None);

        spawn_local(async move {
            match repo.save("category", &category).await {
                Ok(_) => {
                    set_new_name.set(String::new());
                    set_saved.set(true);
                    refresh_counter.update(|n| *n += 1);
                    gloo_timers::future::TimeoutFuture::new(1500).await;
                    set_saved.set(false);
                }
                Err(e) => set_error_msg.set(Some(format!("Save failed: {e:?}"))),
            }
        });
    };

    view! {
        <div class="categories">
            <h1>"Categories"</h1>
            {move || error_msg.get().map(|msg| view! { <p class="error">{msg}</p> })}
            {move || saved.get().then(|| view! { <p class="saved">"Category added!"</p> })}
            <form on:submit=on_submit>
                <input
                    type="text"
                    placeholder="New category name"
                    prop:value=new_name
                    on:input=move |ev| set_new_name.set(event_target_value(&ev))
                    required
                />
                <button type="submit">"Add"</button>
            </form>
            <Suspense fallback=|| view! { <p>"Loading…"</p> }>
                <ul>
                    {move || categories.get().unwrap_or_default().into_iter()
                        .map(|name| view! { <li>{name}</li> })
                        .collect::<Vec<_>>()}
                </ul>
            </Suspense>
        </div>
    }
}
```

- [ ] **Step 2: Build and manually test**

Run `trunk serve`, navigate to `/categories`. Add a new category and verify it appears in the list and in the Entry form's dropdown.

- [ ] **Step 3: Commit**

```bash
git add crates/sumptureg-app/src/pages/categories.rs
git commit -m "feat: implement category management page"
```

---

## Task 10: sumptureg-app — Conflict Resolution UI

**Files:**
- Modify: `crates/sumptureg-app/src/pages/conflicts.rs`
- Modify: `crates/sumptureg-app/src/app.rs` (show conflict badge count)

**Interfaces:**
- Consumes: `Repository::get()` returning `Vec<ObjectVersion<T>>` with len > 1 indicating conflict
- Produces: UI for viewing both sides and calling `resolve_conflict()`

- [ ] **Step 1: Implement conflicts.rs**

```rust
use std::rc::Rc;
use leptos::prelude::*;
use rustend_client::{Repository, types::{IndexRange, VersionContent, ObjectVersion}};
use rustend_core::{ObjectId, RevisionId};
use sumptureg_core::Expense;
use wasm_bindgen_futures::spawn_local;

#[derive(Clone)]
struct ConflictedExpense {
    object_id: ObjectId,
    versions: Vec<ObjectVersion<Expense>>,
}

#[component]
pub fn Conflicts() -> impl IntoView {
    let repo_signal = use_context::<RwSignal<Option<Rc<Repository>>>>()
        .expect("repository context");
    let refresh = RwSignal::new(0u32);

    let conflicts = Resource::new(
        move || (repo_signal.get(), refresh.get()),
        |(repo, _)| async move {
            let Some(repo) = repo else { return vec![] };
            let all = repo
                .query_by_index::<Expense>("expenses_by_date", IndexRange::All)
                .await
                .unwrap_or_default();

            // Collect object_ids, then re-fetch each to get all heads
            let mut seen: std::collections::HashSet<ObjectId> = Default::default();
            let mut conflicted: Vec<ConflictedExpense> = vec![];
            for v in all {
                if seen.insert(v.object_id) {
                    let versions = repo.get::<Expense>(v.object_id).await.unwrap_or_default();
                    if versions.len() > 1 {
                        conflicted.push(ConflictedExpense { object_id: v.object_id, versions });
                    }
                }
            }
            conflicted
        },
    );

    view! {
        <div class="conflicts">
            <h1>"Conflicts"</h1>
            <Suspense fallback=|| view! { <p>"Loading…"</p> }>
                {move || {
                    let items = conflicts.get().unwrap_or_default();
                    if items.is_empty() {
                        return view! { <p>"No conflicts. ✓"</p> }.into_any();
                    }
                    view! {
                        <p class="notice">{items.len()}" conflict(s) need resolution."</p>
                        {items.into_iter().map(|conflict| {
                            view! {
                                <ConflictItem
                                    conflict=conflict
                                    on_resolved=move || refresh.update(|n| *n += 1)
                                    repo=repo_signal.get_untracked()
                                />
                            }
                        }).collect::<Vec<_>>()}
                    }.into_any()
                }}
            </Suspense>
        </div>
    }
}

#[component]
fn ConflictItem(
    conflict: ConflictedExpense,
    on_resolved: impl Fn() + 'static + Clone,
    repo: Option<Rc<Repository>>,
) -> impl IntoView {
    let (chosen_idx, set_chosen_idx) = signal(0usize);

    let versions = conflict.versions.clone();
    let resolve = {
        let versions = versions.clone();
        let repo = repo.clone();
        let on_resolved = on_resolved.clone();
        move |_| {
            let idx = chosen_idx.get_untracked();
            let chosen = &versions[idx];
            let VersionContent::Active(ref expense) = chosen.content else { return };
            let expense = expense.clone();
            let parents: Vec<RevisionId> = versions.iter().map(|v| v.revision_id).collect();
            let object_id = conflict.object_id;
            let repo = repo.clone();
            let on_resolved = on_resolved.clone();
            spawn_local(async move {
                let Some(repo) = repo else { return };
                let _ = repo
                    .resolve_conflict(
                        object_id,
                        &parents,
                        rustend_client::types::VersionContent::Active(expense),
                    )
                    .await;
                on_resolved();
            });
        }
    };

    view! {
        <div class="conflict-item">
            <h3>"Expense conflict (object "{conflict.object_id.0.to_string()}")"</h3>
            <div class="versions">
                {versions.iter().enumerate().map(|(i, v)| {
                    let is_chosen = move || chosen_idx.get() == i;
                    let label = match &v.content {
                        VersionContent::Active(e) => format!(
                            "{} {} — {} — {}",
                            e.amount, e.currency, e.date, e.category_id
                        ),
                        VersionContent::Deleted => "(deleted)".into(),
                    };
                    view! {
                        <label class=move || if is_chosen() { "version chosen" } else { "version" }>
                            <input
                                type="radio"
                                name=conflict.object_id.0.to_string()
                                prop:checked=is_chosen
                                on:change=move |_| set_chosen_idx.set(i)
                            />
                            {label}
                        </label>
                    }
                }).collect::<Vec<_>>()}
            </div>
            <button on:click=resolve>"Resolve with chosen version"</button>
        </div>
    }
}
```

- [ ] **Step 2: Update app.rs to show conflict badge**

In `app.rs`, load the conflict count from the repository and display it on the Conflicts nav link. Add a `conflict_count` signal provided as context and updated after each sync.

```rust
// Add to App component before the Router:
let (conflict_count, set_conflict_count) = signal(0u32);
provide_context(set_conflict_count);

// Conflicts nav item with badge:
<A href="/conflicts">
    "Conflicts"
    {move || (conflict_count.get() > 0).then(|| view! {
        <span class="badge">{conflict_count.get()}</span>
    })}
</A>
```

Update `main.rs` to count conflicts after sync and call `set_conflict_count`. After sync completes, query all expense object IDs, call `repo.get()` on each, and count those with `len() > 1`.

- [ ] **Step 3: Build and manually test**

Force a conflict by editing the same expense object via direct DB manipulation, then open the app. Verify the conflicts count badge appears and the resolution UI shows both versions.

- [ ] **Step 4: Commit**

```bash
git add crates/sumptureg-app/src/pages/conflicts.rs crates/sumptureg-app/src/app.rs crates/sumptureg-app/src/main.rs
git commit -m "feat: implement conflict resolution UI with manual version selection"
```

---

## Task 11: PWA — Manifest & Service Worker

**Files:**
- Create: `crates/sumptureg-app/manifest.json`
- Create: `crates/sumptureg-app/sw.js`
- Modify: `crates/sumptureg-app/index.html` (register service worker)

- [ ] **Step 1: Create manifest.json**

```json
{
  "name": "SumptuReg",
  "short_name": "SumptuReg",
  "description": "Track shared daily expenses",
  "start_url": "/",
  "display": "standalone",
  "background_color": "#ffffff",
  "theme_color": "#2563eb",
  "icons": [
    { "src": "/icon-192.png", "sizes": "192x192", "type": "image/png" },
    { "src": "/icon-512.png", "sizes": "512x512", "type": "image/png" }
  ]
}
```

Create placeholder icons (192×192 and 512×512 PNG files). These can be simple colored squares generated with any tool; replace with real icons later.

- [ ] **Step 2: Create sw.js**

```javascript
const CACHE_NAME = 'sumptureg-v1';

// Trunk injects hashed filenames; we cache everything except API calls
self.addEventListener('install', event => {
  event.waitUntil(
    caches.open(CACHE_NAME).then(cache =>
      cache.addAll(['/index.html', '/manifest.json'])
    ).then(() => self.skipWaiting())
  );
});

self.addEventListener('activate', event => {
  event.waitUntil(
    caches.keys().then(keys =>
      Promise.all(
        keys.filter(k => k !== CACHE_NAME).map(k => caches.delete(k))
      )
    ).then(() => self.clients.claim())
  );
});

self.addEventListener('fetch', event => {
  // Never cache API calls — let them go to the network (or fail offline)
  if (event.request.url.includes('/api/')) return;

  event.respondWith(
    caches.match(event.request).then(cached => {
      if (cached) return cached;
      return fetch(event.request).then(response => {
        if (!response || response.status !== 200 || response.type !== 'basic') {
          return response;
        }
        const toCache = response.clone();
        caches.open(CACHE_NAME).then(cache => cache.put(event.request, toCache));
        return response;
      });
    })
  );
});
```

- [ ] **Step 3: Update index.html to register SW and link manifest**

```html
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0" />
    <title>SumptuReg</title>
    <link rel="manifest" href="/manifest.json" />
    <meta name="theme-color" content="#2563eb" />
</head>
<body>
    <script type="module" data-trunk src="src/main.rs"></script>
    <script>
      if ('serviceWorker' in navigator) {
        window.addEventListener('load', () => {
          navigator.serviceWorker.register('/sw.js');
        });
      }
    </script>
</body>
</html>
```

Update `Trunk.toml` to copy SW and manifest as static files:

```toml
[build]
target = "index.html"

[[proxy]]
rewrite = "/api/"
backend = "http://127.0.0.1:3000/"

[[hooks]]
stage = "pre_build"
command = "bash"
command_arguments = ["-c", "cp sw.js dist/ && cp manifest.json dist/ && cp icon-192.png dist/ && cp icon-512.png dist/ 2>/dev/null || true"]
```

- [ ] **Step 4: Build and verify PWA**

```bash
cd crates/sumptureg-app && trunk build
```

Open in Firefox with devtools Network tab. Verify:
- `manifest.json` loads
- Service worker registers (Application tab → Service Workers)
- WASM and JS files are cached (Application tab → Cache Storage)
- After reload with network disabled, app still loads

- [ ] **Step 5: Commit**

```bash
git add crates/sumptureg-app/manifest.json crates/sumptureg-app/sw.js crates/sumptureg-app/index.html crates/sumptureg-app/Trunk.toml
git commit -m "feat: add PWA manifest and service worker for offline app shell caching"
```

---

## Task 12: Nix Packaging

**Files:**
- Modify: `flake.nix` (add `packages.${system}.default` derivation)
- Create: `crates/sumptureg-server/src/main.rs` (ensure `SUMPTUREG_DIST` env var fallback for non-embed builds — optional)

**Goal:** `nix build` produces a single binary `sumptureg` that serves both the API and the embedded frontend.

- [ ] **Step 1: Add crane to flake inputs**

Update `flake.nix` inputs:

```nix
inputs = {
  nixpkgs.url = "github:nixos/nixpkgs?ref=nixos-unstable";
  fenix = {
    url = "github:nix-community/fenix";
    inputs.nixpkgs.follows = "nixpkgs";
  };
  crane.url = "github:ipetkov/crane";
};
```

Run `nix flake update` to update `flake.lock`.

- [ ] **Step 2: Add package derivation to flake.nix outputs**

Add inside `outputs`:

```nix
let
  craneLib = (crane.mkLib pkgs).overrideToolchain rustToolchain;

  # Step 1: build the WASM frontend with Trunk
  frontend = pkgs.stdenv.mkDerivation {
    name = "sumptureg-frontend";
    src = ./crates/sumptureg-app;
    nativeBuildInputs = [ rustToolchain pkgs.trunk pkgs.wasm-pack ];
    buildPhase = "trunk build --release";
    installPhase = "cp -r dist $out";
  };

  # Step 2: build the server binary with the frontend embedded
  server = craneLib.buildPackage {
    src = craneLib.cleanCargoSource ./.;
    pname = "sumptureg-server";
    cargoExtraArgs = "-p sumptureg-server";
    preBuild = ''
      mkdir -p crates/sumptureg-app/dist
      cp -r ${frontend}/* crates/sumptureg-app/dist/
    '';
    buildInputs = [ pkgs.openssl pkgs.postgresql.lib ];
    nativeBuildInputs = [ pkgs.pkg-config ];
    PKG_CONFIG_PATH = "${pkgs.openssl.dev}/lib/pkgconfig";
  };
in
{
  packages.${system}.default = server;
  packages.${system}.frontend = frontend;
}
```

- [ ] **Step 3: Build and verify**

```bash
nix build
./result/bin/sumptureg --help  # or start with a config.toml
```

Expected: single binary that starts an HTTP server.

- [ ] **Step 4: Commit**

```bash
git add flake.nix flake.lock
git commit -m "feat: add Nix package derivation building Trunk frontend + embedded server binary"
```

---

## Verification Checklist

Run through these end-to-end scenarios after all tasks are complete:

**Scenario 1 — Basic expense logging and sync:**
- [ ] Start server (`cargo run -p sumptureg-server` with `config.toml`)
- [ ] Open app in browser, log an expense
- [ ] Sync runs automatically; verify expense appears in `/api/changes/query` response
- [ ] Open app in second browser profile (simulating second device); verify expense appears after sync

**Scenario 2 — Offline entry:**
- [ ] Open app, disable network (browser devtools or OS)
- [ ] Log expense — should save locally
- [ ] Re-enable network — sync indicator turns green; expense syncs

**Scenario 3 — Categories:**
- [ ] Add a new category
- [ ] After sync, confirm new category appears in entry form on second device

**Scenario 4 — Offline first open:**
- [ ] Clear IndexedDB (browser devtools → Application → IndexedDB → delete)
- [ ] Disable network
- [ ] Open app — "Sync required to load categories" notice appears in entry form

**Scenario 5 — Historical data:**
- [ ] Navigate Summary to a month older than 3 months
- [ ] Observe network request to `/api/changes/query` with date filter
- [ ] Expenses for that month load after fetch

**Scenario 6 — Conflict resolution:**
- [ ] On device A: edit expense to amount 10.00, do not sync
- [ ] On device B: edit same expense to amount 20.00, do not sync
- [ ] Sync both — conflict badge appears
- [ ] Open Conflicts screen, select one version, resolve
- [ ] After sync, both devices show the resolved value

**Scenario 7 — PWA install:**
- [ ] Open in Firefox, verify "Install" prompt or manual install works
- [ ] Kill network, reload from home screen — app loads from cache
