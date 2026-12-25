//! A pool gets its connections back: from a transaction dropped by an early return or a `?`, whose
//! rows are not there and whose next user is outside it, and from acquires that time out as another
//! task gives its connection back.
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use std::time::Duration;

async fn early(pool: &PgPool, n: i64) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query("INSERT INTO t VALUES ($1)").bind(n).execute(&mut *tx).await?;
    if n > 0 {
        return Ok(());
    }
    tx.commit().await?;
    Ok(())
}

async fn failing(pool: &PgPool) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query("INSERT INTO t VALUES (2)").execute(&mut *tx).await?;
    sqlx::query("SELECT 1 / 0").execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let url = std::env::var("DATABASE_URL").unwrap_or_default();
    let watcher = PgPoolOptions::new().max_connections(1).connect(&url).await?;
    let own = std::env::var("CASE_PG").unwrap_or_default();
    let data: String = sqlx::query_scalar("SELECT current_setting('data_directory')").fetch_one(&watcher).await?;
    assert!(!own.is_empty() && data.starts_with(&own), "not the case's own server");
    sqlx::query("CREATE TABLE t (n int8)").execute(&watcher).await?;

    // One connection: whoever comes next gets the one the transaction was on.
    let pool = PgPoolOptions::new().max_connections(1).acquire_timeout(Duration::from_secs(60)).connect(&url).await?;
    let first: i32 = sqlx::query_scalar("SELECT pg_backend_pid()").fetch_one(&pool).await?;
    for round in 0..3_i64 {
        early(&pool, 1).await?;
        sqlx::query("INSERT INTO t VALUES ($1)").bind(10 + round).execute(&pool).await?;
        match failing(&pool).await {
            Ok(()) => println!("committed"),
            Err(e) => println!("{e}"),
        }
        sqlx::query("INSERT INTO t VALUES ($1)").bind(20 + round).execute(&pool).await?;
        // What another connection sees is committed.
        let seen: i64 = sqlx::query_scalar("SELECT sum(n)::int8 FROM t").fetch_one(&watcher).await?;
        let dropped: i64 = sqlx::query_scalar("SELECT count(*) FROM t WHERE n < 10").fetch_one(&watcher).await?;
        println!("{seen} {dropped}");
    }
    let last: i32 = sqlx::query_scalar("SELECT pg_backend_pid()").fetch_one(&pool).await?;
    println!("the same connection: {}", first == last);

    // A holder gives its connection back about when the other stops waiting for it.
    // Making a pool waits no longer than an acquire does, so under load it is tried again.
    let mut made = None;
    for _ in 0..600 {
        if let Ok(pool) = PgPoolOptions::new().max_connections(1).acquire_timeout(Duration::from_millis(100)).connect(&url).await {
            made = Some(pool);
            break;
        }
    }
    let small = made.expect("no pool");
    let mut rounds = 0;
    for round in 0..100_u64 {
        let held = small.clone();
        let holder = tokio::spawn(async move {
            let got = sqlx::query("SELECT pg_sleep(0.095)").execute(&held).await;
            got.is_ok()
        });
        tokio::time::sleep(Duration::from_millis(1 + round % 8)).await;
        let _ = sqlx::query("SELECT 1").execute(&small).await;
        let _ = holder.await;
        rounds += 1;
    }
    println!("{rounds}");
    // The pool of one still hands its connection out, and holds no more than one.
    let mut answered = 0;
    for _ in 0..1200 {
        if sqlx::query("SELECT 1").execute(&small).await.is_ok() {
            answered += 1;
        }
        if answered == 10 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    println!("{answered}");
    let mut open: i64 = 0;
    for _ in 0..1200 {
        open = sqlx::query_scalar("SELECT count(*) FROM pg_stat_activity WHERE datname = current_database()")
            .fetch_one(&watcher)
            .await?;
        if open <= 3 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    println!("{open}");
    Ok(())
}
