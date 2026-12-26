//! `chrono`'s times bound and read by a program that asks nothing else of them, and what of a
//! microsecond is left over cut towards 2000 on both sides of it.
//@ gaps-in: chrono iana-time-zone num-traits
use chrono::{DateTime, NaiveDate, NaiveDateTime, Utc};
use sqlx::Row;
use sqlx::postgres::PgPoolOptions;

struct Seen {
    n: i32,
    at: DateTime<Utc>,
}

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let url = std::env::var("DATABASE_URL").unwrap_or_default();
    let pool = PgPoolOptions::new().max_connections(1).connect(&url).await?;
    let here: String = sqlx::query_scalar("SHOW data_directory").fetch_one(&pool).await?;
    assert!(here.contains("case-pg."), "not the case's own server: {here}");
    sqlx::query("SET TIME ZONE 'UTC'").execute(&pool).await?;
    sqlx::query("CREATE TABLE t (n int, at timestamptz, wall timestamp)").execute(&pool).await?;
    let days = [(1999, 12, 31), (2000, 1, 1), (1969, 12, 31), (2025, 2, 28), (1, 1, 1)];
    for (n, (y, m, d)) in days.into_iter().enumerate() {
        for (k, nanos) in [0, 999_999_500, 999, 1_000, 123_456_789].into_iter().enumerate() {
            let wall: NaiveDateTime = NaiveDate::from_ymd_opt(y, m, d).unwrap().and_hms_nano_opt(23, 59, 59, nanos).unwrap();
            let at: DateTime<Utc> = wall.and_utc();
            sqlx::query("INSERT INTO t VALUES ($1, $2, $3)")
                .bind((n * 10 + k) as i32)
                .bind(at)
                .bind(wall)
                .execute(&pool)
                .await?;
        }
    }
    let rows = sqlx::query("SELECT n, at, at::text AS a, wall::text AS w FROM t ORDER BY n").fetch_all(&pool).await?;
    let mut last: Option<DateTime<Utc>> = None;
    for row in &rows {
        let seen = Seen { n: row.get("n"), at: row.get("at") };
        println!("{} {} {} {:?}", seen.n, row.get::<String, _>("a"), row.get::<String, _>("w"), last.map(|l| l < seen.at));
        last = Some(seen.at);
    }
    // Read alone, in a list and as a date, from what the server itself wrote.
    let texts = [
        "1999-12-31 23:59:59.999999", "1999-12-31 23:59:59.000001", "2000-01-01 00:00:00.000001", "1970-01-01 00:00:00",
        "1969-12-31 23:59:59.999999", "1969-12-31 23:59:58.5", "1900-02-28 12:00:00.123456", "0001-01-01 00:00:00.000001",
        "0044-03-15 06:00:00.25 BC", "9999-12-31 23:59:59.999999",
    ];
    for text in texts {
        let row = sqlx::query("SELECT $1::text::timestamptz AS at, $1::text::timestamp AS wall, $1::text::timestamp::date AS day, ARRAY[$1::text::timestamptz] AS ats")
            .bind(text)
            .fetch_one(&pool)
            .await?;
        let (at, wall): (DateTime<Utc>, NaiveDateTime) = (row.get("at"), row.get("wall"));
        let (day, ats): (NaiveDate, Vec<DateTime<Utc>>) = (row.get("day"), row.get("ats"));
        println!("{at:?} {wall:?} {day:?} {ats:?}");
        let same: bool = sqlx::query_scalar("SELECT $1 = $2::text::timestamptz AND $3 = $2::text::timestamp AND $4 = $2::text::timestamp::date")
            .bind(at)
            .bind(text)
            .bind(wall)
            .bind(day)
            .fetch_one(&pool)
            .await?;
        println!("{same}");
    }
    Ok(())
}
