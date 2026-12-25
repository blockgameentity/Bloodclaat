//! `chrono`'s `DateTime<Utc>`, `NaiveDateTime` and `NaiveDate` bound and read, alone, as an `Option`
//! and in an array, to the microsecond and on both sides of 2000.
//@ gaps-in: chrono iana-time-zone num-traits
use chrono::{DateTime, NaiveDate, NaiveDateTime, Utc};
use sqlx::Row;
use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let url = std::env::var("DATABASE_URL").unwrap_or_default();
    let pool = PgPoolOptions::new().max_connections(1).connect(&url).await?;
    let here: String = sqlx::query_scalar("SHOW data_directory").fetch_one(&pool).await?;
    assert!(here.contains("case-pg."), "not the case's own server: {here}");
    sqlx::query("SET TIME ZONE 'UTC'").execute(&pool).await?;
    sqlx::query("CREATE TABLE t (n int, at timestamptz, wall timestamp, day date)").execute(&pool).await?;
    let times: [(i64, u32); 4] = [(0, 0), (946684799, 999999000), (1766666096, 123456000), (-62000000000, 7000)];
    for (n, (secs, nanos)) in times.iter().enumerate() {
        let at: DateTime<Utc> = DateTime::from_timestamp(*secs, *nanos).unwrap();
        sqlx::query("INSERT INTO t VALUES ($1, $2, $3, $4)")
            .bind(n as i32)
            .bind(at)
            .bind(at.naive_utc())
            .bind(at.date_naive())
            .execute(&pool)
            .await?;
    }
    let rows = sqlx::query("SELECT at, wall, day, at::text AS a, wall::text AS w, day::text AS d FROM t ORDER BY n")
        .fetch_all(&pool)
        .await?;
    for row in &rows {
        let at: DateTime<Utc> = row.get("at");
        let wall: NaiveDateTime = row.get("wall");
        let day: NaiveDate = row.get("day");
        println!("{} {} | {} | {}", row.get::<String, _>("a"), row.get::<String, _>("w"), row.get::<String, _>("d"), day);
        println!("{} {} {}", at.timestamp_micros(), wall.and_utc().timestamp_micros(), at == wall.and_utc());
    }
    let since = DateTime::from_timestamp(946684800, 0).unwrap();
    let later: Vec<DateTime<Utc>> = sqlx::query_scalar("SELECT at FROM t WHERE at >= $1 ORDER BY at")
        .bind(since)
        .fetch_all(&pool)
        .await?;
    println!("{later:?}");
    let none: Option<DateTime<Utc>> = sqlx::query_scalar("SELECT NULL::timestamptz").fetch_one(&pool).await?;
    let some: Option<NaiveDate> = sqlx::query_scalar("SELECT $1::date + 40")
        .bind(Some(NaiveDate::from_ymd_opt(2024, 2, 1).unwrap()))
        .fetch_one(&pool)
        .await?;
    println!("{none:?} {some:?}");
    let days: Vec<NaiveDate> = sqlx::query_scalar("SELECT array_agg(day ORDER BY n) FROM t").fetch_one(&pool).await?;
    println!("{days:?}");
    let wrong = sqlx::query("SELECT 1::int4 AS x").fetch_one(&pool).await?;
    if let Err(e) = wrong.try_get::<DateTime<Utc>, _>("x") {
        println!("{e}");
    }
    Ok(())
}
