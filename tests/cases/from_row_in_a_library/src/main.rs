//! A derived `FromRow` in a library, beside one of a struct that an async function of it declares. The program
//! does not call that one: `query_as` into such a struct is a gap.
//@ as-dependency: rows
use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let url = std::env::var("DATABASE_URL").unwrap_or_default();
    let pool = PgPoolOptions::new().max_connections(1).connect(&url).await?;
    let here: (String,) = sqlx::query_as("SHOW data_directory").fetch_one(&pool).await?;
    assert!(here.0.contains("case-pg."), "not the case's own server: {}", here.0);
    sqlx::query("CREATE TABLE t (kind text, sent_total int8, exam_id int8, handed_in_at text, reopened bool)").execute(&pool).await?;
    sqlx::query("INSERT INTO t VALUES ('a', 1, 7, '2026-01-02T03:04:05Z', true), ('b', 2, 8, NULL, false)").execute(&pool).await?;
    for h in rows::versions::hand_ins(&pool).await? { println!("{} {} {}", h.exam_id, h.handed_in_at.unwrap_or_default(), h.reopened); }
    println!("{:?}", rows::versions::kinds(&pool).await?);
    Ok(())
}
