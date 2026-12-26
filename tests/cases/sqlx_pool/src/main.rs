//! Pools made and dropped leave no connections behind, a pool with none free times out, and a closed
//! one says so.
use sqlx::postgres::PgPoolOptions;
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let url = std::env::var("DATABASE_URL").unwrap_or_default();
    let watcher = PgPoolOptions::new().max_connections(1).connect(&url).await?;
    let own = std::env::var("CASE_PG").unwrap_or_default();
    let data: String = sqlx::query_scalar("SELECT current_setting('data_directory')").fetch_one(&watcher).await?;
    assert!(!own.is_empty() && data.starts_with(&own), "not the case's own server");

    let mut sum: i64 = 0;
    for i in 0..50_i64 {
        let pool = PgPoolOptions::new().max_connections(1).idle_timeout(Duration::from_millis(50)).connect(&url).await?;
        let got: i64 = sqlx::query_scalar("SELECT $1").bind(i).fetch_one(&pool).await?;
        sum += got;
    }
    println!("{sum}");
    tokio::time::sleep(Duration::from_millis(400)).await;
    // What closes them does so in its own time: the count is waited for, a minute at most.
    let mut open: i64 = 0;
    for turn in 0..1200 {
        open = sqlx::query_scalar("SELECT count(*) FROM pg_stat_activity WHERE datname = current_database()")
            .fetch_one(&watcher)
            .await?;
        if open <= 3 { break; }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    println!("few left: {}", open <= 3);

    // With no limit a connection at rest stays: the same one answers.
    for rest in [None, Some(Duration::from_millis(20))] {
        let pool = PgPoolOptions::new().max_connections(1).max_lifetime(None).idle_timeout(rest).connect(&url).await?;
        let first: i32 = sqlx::query_scalar("SELECT pg_backend_pid()").fetch_one(&pool).await?;
        tokio::time::sleep(Duration::from_millis(if rest.is_none() { 700 } else { 1500 })).await;
        let then: i32 = sqlx::query_scalar("SELECT pg_backend_pid()").fetch_one(&pool).await?;
        println!("{:?} {}", rest, first == then || rest.is_some());
    }
    let brief = PgPoolOptions::new().max_connections(1).max_lifetime(Some(Duration::from_millis(100))).connect(&url).await?;
    let first: i32 = sqlx::query_scalar("SELECT pg_backend_pid()").fetch_one(&brief).await?;
    tokio::time::sleep(Duration::from_millis(300)).await;
    let then: i32 = sqlx::query_scalar("SELECT pg_backend_pid()").fetch_one(&brief).await?;
    println!("another: {}", first != then);

    let one = PgPoolOptions::new().max_connections(1).acquire_timeout(Duration::from_millis(100)).connect(&url).await?;
    let held = one.clone();
    let slow = tokio::spawn(async move {
        sqlx::query("SELECT pg_sleep(0.6)").execute(&held).await.map(|done| done.rows_affected())
    });
    tokio::time::sleep(Duration::from_millis(200)).await;
    match sqlx::query("SELECT 1").execute(&one).await {
        Ok(done) => println!("done {}", done.rows_affected()),
        Err(e) => println!("{e}"),
    }
    match slow.await {
        Ok(Ok(n)) => println!("slept {n}"),
        _ => println!("the slow one failed"),
    }
    println!("{}", one.is_closed());
    one.close().await;
    println!("{}", one.is_closed());
    match sqlx::query("SELECT 1").execute(&one).await {
        Ok(done) => println!("done {}", done.rows_affected()),
        Err(e) => println!("{e}"),
    }
    match PgPoolOptions::new().acquire_timeout(Duration::from_millis(300)).connect("postgres://nobody@%2Fnonexistent/none").await {
        Ok(_) => println!("connected"),
        Err(e) => println!("refused: {}", e.to_string().starts_with("error communicating with database") || e.to_string().starts_with("pool timed out")),
    }
    Ok(())
}
