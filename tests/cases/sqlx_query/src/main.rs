//! `sqlx` against a server of the case's own: binds, rows, scalars, the affected count and the errors.

use sqlx::postgres::{PgPool, PgPoolOptions, PgRow};
use sqlx::Row;

fn show(error: &sqlx::Error) -> String {
    match error {
        sqlx::Error::Database(db) => format!("db {:?} {:?} {}", db.code(), db.constraint(), db),
        sqlx::Error::RowNotFound => format!("none: {error}"),
        other => format!("other: {other}"),
    }
}

fn line(row: &PgRow) -> String {
    let id: i64 = row.get("id");
    let name: String = row.get("name");
    let small: i32 = row.get("small");
    let flag: bool = row.get("flag");
    let ratio: f64 = row.get("ratio");
    let data: Vec<u8> = row.get("data");
    let note: Option<String> = row.get("note");
    format!("{id} {name:?} {small} {flag} {ratio} {data:?} {note:?}")
}

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let url = std::env::var("DATABASE_URL").unwrap_or_default();
    let pool: PgPool = PgPoolOptions::new().max_connections(2).connect(&url).await?;
    // Before the first statement: the server is the case's own, not one of the machine's.
    let own = std::env::var("CASE_PG").unwrap_or_default();
    let data: String = sqlx::query_scalar("SELECT current_setting('data_directory')").fetch_one(&pool).await?;
    assert!(!own.is_empty() && data.starts_with(&own), "not the case's own server");
    let done = sqlx::query(
        "CREATE TABLE t (id BIGINT CONSTRAINT t_pk PRIMARY KEY, name TEXT NOT NULL, small INT NOT NULL, \
         flag BOOL NOT NULL, ratio DOUBLE PRECISION NOT NULL, data BYTEA NOT NULL, note TEXT)",
    )
    .execute(&pool)
    .await?;
    println!("{}", done.rows_affected());

    for (id, name, note) in [(1i64, "a", Some("first")), (2, "æ'; --", None), (i64::MIN, "", Some(""))] {
        let data: Vec<u8> = vec![0, 255, id as u8];
        let done = sqlx::query("INSERT INTO t VALUES ($1, $2, $3, $4, $5, $6, $7)")
            .bind(id)
            .bind(name)
            .bind(-7i32)
            .bind(id > 1)
            .bind(1.5f64 / 3.0)
            .bind(&data)
            .bind(note)
            .execute(&pool)
            .await?;
        println!("{}", done.rows_affected());
    }

    for row in sqlx::query("SELECT * FROM t ORDER BY id").fetch_all(&pool).await? {
        println!("{}", line(&row));
    }
    let one = sqlx::query("SELECT * FROM t WHERE id = $1").bind(2i64).fetch_optional(&pool).await?;
    println!("{}", one.is_some());
    let none = sqlx::query("SELECT * FROM t WHERE id = $1").bind(9i64).fetch_optional(&pool).await?;
    println!("{}", none.is_some());
    if let Err(e) = sqlx::query("SELECT * FROM t WHERE id = $1").bind(9i64).fetch_one(&pool).await {
        println!("{}", show(&e));
    }

    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM t").fetch_one(&pool).await?;
    let names: Vec<String> = sqlx::query_scalar("SELECT name FROM t ORDER BY id").fetch_all(&pool).await?;
    let note: Option<Option<String>> = sqlx::query_scalar("SELECT note FROM t WHERE id = 2").fetch_optional(&pool).await?;
    println!("{count} {names:?} {note:?}");

    let row = sqlx::query("SELECT 1::INT4 AS n, NULL::TEXT AS t, 'x'::VARCHAR AS v").fetch_one(&pool).await?;
    match row.try_get::<i64, _>("n") {
        Ok(v) => println!("ok {v}"),
        Err(e) => println!("{}", show(&e)),
    }
    for name in ["t", "v", "w"] {
        match row.try_get::<String, _>(name) {
            Ok(v) => println!("ok {v}"),
            Err(e) => println!("{}", show(&e)),
        }
    }

    for bad in ["INSERT INTO t VALUES (1, 'b', 0, true, 0, '', NULL)", "INSERT INTO t (id) VALUES (5)", "SELEC 1", "SELECT 1; SELECT 2"] {
        match sqlx::query(bad).execute(&pool).await {
            Ok(done) => println!("done {}", done.rows_affected()),
            Err(e) => println!("{}", show(&e)),
        }
    }
    pool.close().await;
    if let Err(e) = sqlx::query("SELECT 1").execute(&pool).await {
        println!("{}", show(&e));
    }
    Ok(())
}
