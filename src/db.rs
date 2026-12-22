use sqlx::sqlite::{SqlitePool, SqlitePoolOptions};
use std::env;

pub async fn create_pool() -> Result<SqlitePool, sqlx::Error> {
    let sql_url = env::var("SQL_URL").unwrap_or_else(|_| {
        "sqlite://data/rustapi.db?mode=rwc".to_string()
    });

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .min_connections(3)
        .acquire_timeout(std::time::Duration::from_secs(3))
        .idle_timeout(std::time::Duration::from_secs(60))
        .connect(&sql_url)
        .await?;

    Ok(pool)
}


pub async fn init_schema(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS users (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            email TEXT NOT NULL UNIQUE
        )
        "#,
    )
    .execute(pool)
    .await?;

    println!("schema initialized");

    Ok(())
}


pub async fn init_data(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO users (name, email)
        VALUES (?1, ?2)
        "#,
    )
    .bind("Alice")
    .bind("alice@example.com")
    .execute(pool)
    .await?;

    println!("data initialized");

    Ok(())
}