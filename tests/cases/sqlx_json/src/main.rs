//! `serde_json::Value` bound to and read from `jsonb` and `json` columns, alone and as an `Option`.
//! With `preserve_order`: a `json` column gives its keys back as they were written, a `jsonb` one sorted by PostgreSQL.
//! No `==` of two: indexmap's is a gap.
//! No float: writing one is a gap of `serde_json` (`zmij`), with or without a database.
//@ gaps-in: serde_json serde_core indexmap hashbrown equivalent foldhash memchr itoa zmij core
use serde_json::{Value, json};
use sqlx::Row;
use sqlx::postgres::PgPoolOptions;

struct Mail<'a> {
    facts: Option<&'a Value>,
}

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let url = std::env::var("DATABASE_URL").unwrap_or_default();
    let pool = PgPoolOptions::new().max_connections(1).connect(&url).await?;
    let here: String = sqlx::query_scalar("SHOW data_directory").fetch_one(&pool).await?;
    assert!(here.contains("case-pg."), "not the case's own server: {here}");
    sqlx::query("CREATE TABLE t (n int, b jsonb, p json)").execute(&pool).await?;
    let docs = [
        json!(null),
        json!({"name": "a \"quoted\" é", "list": [1, -2, 3, true, null], "in": {"z": 1, "a": 18446744073709551615u64}}),
        json!("text"),
        json!([]),
    ];
    for (n, doc) in docs.iter().enumerate() {
        sqlx::query("INSERT INTO t VALUES ($1, $2, $3)")
            .bind(n as i32)
            .bind(doc.clone())
            .bind(doc.clone())
            .execute(&pool)
            .await?;
    }
    let rows = sqlx::query("SELECT b, p, b::text AS bt, p::text AS pt FROM t ORDER BY n").fetch_all(&pool).await?;
    for row in &rows {
        let b: Value = row.get("b");
        let p: Value = row.get("p");
        let again = row.try_get::<Option<Value>, _>(0)?;
        println!("{}", again.is_some());
        println!("{} | {}", row.get::<String, _>("bt"), row.get::<String, _>("pt"));
        println!("{b} | {p}");
    }
    // What a struct lends, there or not.
    let facts = json!({"n": 7});
    for mail in [Mail { facts: Some(&facts) }, Mail { facts: None }] {
        let kept: Option<String> = sqlx::query_scalar("SELECT ($1::jsonb)::text").bind(mail.facts).fetch_one(&pool).await?;
        println!("{kept:?} {}", mail.facts.is_some());
    }
    let docs: Vec<Value> = sqlx::query_scalar("SELECT b FROM t ORDER BY n").fetch_all(&pool).await?;
    println!("{}", docs.len());
    let maybes: Vec<Option<Value>> = sqlx::query_scalar("SELECT unnest(ARRAY['{\"a\":1}'::jsonb, NULL])").fetch_all(&pool).await?;
    println!("{maybes:?}");
    let found: Option<Value> = sqlx::query_scalar("SELECT b FROM t WHERE n = 2").fetch_optional(&pool).await?;
    println!("{found:?}");
    let pair: (i32, Value, Option<Value>) = sqlx::query_as("SELECT n, p, NULL::json FROM t WHERE n = 1").fetch_one(&pool).await?;
    println!("{} {} {:?}", pair.0, pair.1, pair.2);
    let odd: Value = sqlx::query_scalar(r#"SELECT '{"z":"\u00e9\ud83d\ude00\n","a":-0.5e1,"a":18446744073709551616}'::json"#)
        .fetch_one(&pool)
        .await?;
    println!("{}", odd.is_object());
    let kept: Value = sqlx::query_scalar(r#"SELECT '{"z":1,"b":{"y":2,"c":3},"a":4}'::json"#).fetch_one(&pool).await?;
    let sorted: Value = sqlx::query_scalar(r#"SELECT '{"z":1,"b":{"y":2,"c":3},"a":4}'::jsonb"#).fetch_one(&pool).await?;
    println!("{kept} {sorted}");
    let none: Option<Value> = sqlx::query_scalar("SELECT NULL::jsonb").fetch_one(&pool).await?;
    let some: Value = sqlx::query_scalar("SELECT jsonb_build_object('n', count(*)) FROM t").fetch_one(&pool).await?;
    println!("{none:?} {some}");
    let wrong = sqlx::query("SELECT 1::int4 AS x").fetch_one(&pool).await?;
    if let Err(e) = wrong.try_get::<Value, _>("x") {
        println!("{e}");
    }
    Ok(())
}
