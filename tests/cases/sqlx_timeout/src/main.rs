//! A query under a `timeout`: one that runs out leaves the pool with its turn and a connection to use,
//! one that is in time answers, and so does the wait for a connection end with its time.
use sqlx::postgres::PgPoolOptions;
use std::time::Duration;
use tokio::time::timeout;

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let url = std::env::var("DATABASE_URL").unwrap_or_default();
    let pool = PgPoolOptions::new().max_connections(1).connect(&url).await?;
    let own = std::env::var("CASE_PG").unwrap_or_default();
    let data: String = sqlx::query_scalar("SELECT current_setting('data_directory')").fetch_one(&pool).await?;
    assert!(!own.is_empty() && data.starts_with(&own), "not the case's own server");

    match timeout(Duration::from_millis(200), sqlx::query("SELECT pg_sleep(2)").execute(&pool)).await {
        Ok(_) => println!("answered"),
        Err(_) => println!("late"),
    }
    let next: i32 = sqlx::query_scalar("SELECT 1").fetch_one(&pool).await?;
    println!("the pool goes on {next}");

    match timeout(Duration::from_secs(5), sqlx::query_scalar("SELECT $1").bind(7_i64).fetch_one(&pool)).await {
        Ok(got) => {
            let n: i64 = got?;
            println!("in time {n}");
        }
        Err(_) => println!("late"),
    }

    let held = pool.clone();
    let slow = tokio::spawn(async move {
        sqlx::query("SELECT pg_sleep(0.6)").execute(&held).await.map(|done| done.rows_affected())
    });
    tokio::time::sleep(Duration::from_millis(200)).await;
    match timeout(Duration::from_millis(100), sqlx::query("SELECT 1").execute(&pool)).await {
        Ok(_) => println!("answered"),
        Err(_) => println!("late for a connection"),
    }
    match slow.await {
        Ok(Ok(n)) => println!("slept {n}"),
        _ => println!("the slow one failed"),
    }
    let after = sqlx::query("SELECT 1").execute(&pool).await?.rows_affected();
    println!("{after}");
    Ok(())
}
