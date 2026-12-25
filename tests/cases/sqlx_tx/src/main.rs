//! Transactions and a connection of one's own: what is committed is seen, what is rolled back or
//! dropped is not, a savepoint ends alone, and each connection goes back to its pool.
use sqlx::postgres::PgPoolOptions;
use sqlx::{PgConnection, PgPool};

async fn add(conn: &mut PgConnection, n: i32) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO t VALUES ($1)").bind(n).execute(&mut *conn).await?;
    Ok(())
}

async fn count(pool: &PgPool) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT count(*) FROM t").fetch_one(pool).await
}

async fn left_early(pool: &PgPool) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    add(&mut tx, 90).await?;
    add(&mut tx, 1).await?;
    tx.commit().await?;
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let url = std::env::var("DATABASE_URL").unwrap_or_default();
    let pool = PgPoolOptions::new().max_connections(2).connect(&url).await?;
    let own = std::env::var("CASE_PG").unwrap_or_default();
    let data: String = sqlx::query_scalar("SELECT current_setting('data_directory')").fetch_one(&pool).await?;
    assert!(!own.is_empty() && data.starts_with(&own), "not the case's own server");
    sqlx::query("CREATE TABLE t (n INT PRIMARY KEY)").execute(&pool).await?;

    let mut tx = pool.begin().await?;
    add(&mut tx, 1).await?;
    let inside: i64 = sqlx::query_scalar("SELECT count(*) FROM t").fetch_one(&mut *tx).await?;
    println!("inside {inside}, outside {}", count(&pool).await?);
    tx.commit().await?;
    println!("committed {}", count(&pool).await?);

    let mut tx = pool.begin().await?;
    add(&mut tx, 2).await?;
    tx.rollback().await?;
    println!("rolled back {}", count(&pool).await?);

    {
        let mut tx = pool.begin().await?;
        add(&mut tx, 3).await?;
    }
    println!("dropped {}", count(&pool).await?);

    // The first insert of `left_early` goes with the second's failure.
    match left_early(&pool).await {
        Ok(()) => println!("done"),
        Err(e) => println!("left early: {}", e.as_database_error().is_some()),
    }
    println!("after {}", count(&pool).await?);

    let mut held = pool.acquire().await?;
    add(&mut held, 4).await?;
    println!("on a connection {}", count(&pool).await?);

    let mut outer = sqlx::Connection::begin(&mut *held).await?;
    add(&mut outer, 5).await?;
    let mut inner = sqlx::Connection::begin(&mut *outer).await?;
    add(&mut inner, 6).await?;
    inner.rollback().await?;
    {
        let mut inner = sqlx::Connection::begin(&mut *outer).await?;
        add(&mut inner, 7).await?;
    }
    let mut inner = sqlx::Connection::begin(&mut *outer).await?;
    add(&mut inner, 8).await?;
    inner.commit().await?;
    outer.commit().await?;
    drop(held);
    let kept: Vec<i32> = sqlx::query_scalar("SELECT n FROM t ORDER BY n").fetch_all(&pool).await?;
    println!("{kept:?}");

    for n in 10..30 {
        let mut tx = pool.begin().await?;
        add(&mut tx, n).await?;
        if n % 2 == 0 {
            tx.commit().await?;
        }
    }
    println!("rows {}", count(&pool).await?);
    pool.close().await;
    Ok(())
}
