//! `query_as` into tuples: the three fetches, `bind`, a column that does not decode and one too few.
use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let url = std::env::var("DATABASE_URL").unwrap_or_default();
    let pool = PgPoolOptions::new().max_connections(1).connect(&url).await?;
    let here: (String,) = sqlx::query_as("SHOW data_directory").fetch_one(&pool).await?;
    assert!(here.0.contains("case-pg."), "not the case's own server: {}", here.0);
    sqlx::query("CREATE TABLE t (id int8, title text, size int4)").execute(&pool).await?;
    sqlx::query("INSERT INTO t VALUES (1, 'a', 10), (2, NULL, 20)").execute(&pool).await?;
    let pairs: Vec<(i64, Option<String>)> = sqlx::query_as("SELECT id, title FROM t ORDER BY id").fetch_all(&pool).await?;
    println!("{pairs:?}");
    let one: Option<(i64, Option<String>, i32)> = sqlx::query_as("SELECT * FROM t WHERE id = $1").bind(2i64).fetch_optional(&pool).await?;
    println!("{one:?}");
    let all = sqlx::query_as::<_, (i64,)>("SELECT id FROM t ORDER BY id").fetch_all(&pool).await?;
    println!("{all:?}");
    for text in ["SELECT id FROM t WHERE id = 3", "SELECT title FROM t ORDER BY id"] {
        match sqlx::query_as::<_, (String, i32)>(text).fetch_one(&pool).await {
            Ok(row) => println!("{row:?}"),
            Err(e) => println!("{e}"),
        }
    }
    let broken: Result<Vec<(i64, String)>, _> = sqlx::query_as("SELECT id, title FROM t ORDER BY id").fetch_all(&pool).await;
    println!("{}", broken.unwrap_err());
    let mut tx = pool.begin().await?;
    let six: (i32, i32, i32, i32, i32, bool) = sqlx::query_as("SELECT 1, 2, 3, 4, 5, true").fetch_one(&mut *tx).await?;
    println!("{six:?}");
    tx.commit().await?;
    let none: Option<(i64,)> = sqlx::query_as("SELECT id FROM t WHERE id = 3").fetch_optional(&pool).await?;
    println!("{none:?}");
    let wrong: Result<(i32, i32), _> = sqlx::query_as("SELECT 1").fetch_one(&pool).await;
    println!("{}", wrong.unwrap_err());
    Ok(())
}
