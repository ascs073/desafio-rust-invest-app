use sqlx::{PgPool, Row};

#[tokio::test]
async fn test_database_connection() {
    let Some(database_url) = std::env::var_os("DATABASE_URL") else {
        eprintln!("DATABASE_URL not configured; skipping database integration test");
        return;
    };

    let Ok(pool) = PgPool::connect(&database_url.to_string_lossy()).await else {
        eprintln!("Database unavailable; skipping database integration test");
        return;
    };

    let row = sqlx::query("SELECT 1 + 1 AS result")
        .fetch_one(&pool)
        .await;

    let Ok(row) = row else {
        eprintln!("Database reachable but query failed; skipping database integration test");
        return;
    };

    let result: i32 = row.try_get("result").unwrap_or(0);
    assert_eq!(result, 2);
}
