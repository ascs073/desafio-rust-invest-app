use sqlx::{postgres::PgPoolOptions, PgPool};
use std::env;

pub async fn connect_db() -> PgPool {
    let database_url = env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgresql://postgres:postgres@localhost:5432/invest_app".to_string());

    PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to connect to Postgres")
}

pub async fn create_tables(pool: &PgPool) {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS users (
            id SERIAL PRIMARY KEY,
            username VARCHAR(255) UNIQUE NOT NULL,
            password_hash VARCHAR(255) NOT NULL
        )",
    )
    .execute(pool)
    .await
    .expect("Failed to create users table");

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS assets (
            id SERIAL PRIMARY KEY,
            user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
            name VARCHAR(255) NOT NULL,
            symbol VARCHAR(50) NOT NULL,
            asset_type VARCHAR(50) NOT NULL DEFAULT 'Ação',
            quantity DOUBLE PRECISION NOT NULL,
            purchase_price DOUBLE PRECISION NOT NULL,
            current_price DOUBLE PRECISION NOT NULL DEFAULT 0,
            notes TEXT
        )",
    )
    .execute(pool)
    .await
    .expect("Failed to create assets table");

    sqlx::query(
        "ALTER TABLE assets ADD COLUMN IF NOT EXISTS asset_type VARCHAR(50) NOT NULL DEFAULT 'Ação'",
    )
    .execute(pool)
    .await
    .ok();

    sqlx::query(
        "ALTER TABLE assets ADD COLUMN IF NOT EXISTS current_price DOUBLE PRECISION NOT NULL DEFAULT 0",
    )
    .execute(pool)
    .await
    .ok();

    sqlx::query(
        "ALTER TABLE assets ADD COLUMN IF NOT EXISTS notes TEXT",
    )
    .execute(pool)
    .await
    .ok();
}
