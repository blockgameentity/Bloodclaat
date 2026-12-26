//! Columns read as types they are not, NULL where no `Option` asks, a value past what its column
//! holds and a text with a NUL: the errors are `sqlx`'s.
use sqlx::postgres::{PgPoolOptions, PgRow};
use sqlx::Row;

fn show<T: std::fmt::Debug>(got: Result<T, sqlx::Error>) {
    match got {
        Ok(v) => println!("ok {v:?}"),
        Err(sqlx::Error::Database(db)) => println!("db {:?} {}", db.code(), db),
        Err(other) => println!("{other}"),
    }
}

fn read(row: &PgRow, column: &str) {
    print!("{column}: ");
    show(row.try_get::<bool, _>(column));
    show(row.try_get::<i16, _>(column));
    show(row.try_get::<i32, _>(column));
    show(row.try_get::<i64, _>(column));
    show(row.try_get::<f32, _>(column));
    show(row.try_get::<f64, _>(column));
    show(row.try_get::<String, _>(column));
    show(row.try_get::<Vec<u8>, _>(column));
    show(row.try_get::<Option<i64>, _>(column));
    show(row.try_get::<Option<String>, _>(column));
}

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let url = std::env::var("DATABASE_URL").unwrap_or_default();
    let pool = PgPoolOptions::new().max_connections(1).connect(&url).await?;
    let own = std::env::var("CASE_PG").unwrap_or_default();
    let data: String = sqlx::query_scalar("SELECT current_setting('data_directory')").fetch_one(&pool).await?;
    assert!(!own.is_empty() && data.starts_with(&own), "not the case's own server");

    let row = sqlx::query(
        "SELECT TRUE AS b, (-32768)::INT2 AS s, (-2147483648)::INT4 AS i, (-9223372036854775808)::INT8 AS l, \
         1.5::FLOAT4 AS f, (-0.1)::FLOAT8 AS d, 'né'::TEXT AS t, 'c'::CHAR(3) AS c, 'x'::NAME AS n, \
         '\\x00ff'::BYTEA AS y, NULL::INT8 AS nl, NULL::TEXT AS nt, 1.25::NUMERIC AS m",
    )
    .fetch_one(&pool)
    .await?;
    for column in ["b", "s", "i", "l", "f", "d", "t", "c", "n", "y", "nl", "nt", "m", "gone"] {
        read(&row, column);
    }
    show(row.try_get::<i64, _>(3));
    show(row.try_get::<i64, _>(13));

    let past = sqlx::query_scalar("SELECT 9223372036854775807::INT8 + $1").bind(1_i64).fetch_one(&pool).await;
    show::<i64>(past);
    show(sqlx::query("CREATE TABLE small(v INT2)").execute(&pool).await.map(|done| done.rows_affected()));
    show(sqlx::query("INSERT INTO small VALUES ($1)").bind(40000_i32).execute(&pool).await.map(|done| done.rows_affected()));
    let nul = sqlx::query_scalar("SELECT $1::TEXT").bind("a\0b").fetch_one(&pool).await;
    show::<String>(nul);
    if let Err(sqlx::Error::Database(db)) = sqlx::query("INSERT INTO nowhere VALUES (1)").execute(&pool).await {
        let kind = match db.code().as_deref() {
            Some("42P01") => "no table",
            Some(_) => "another",
            None => "none",
        };
        let lent = match db.code() {
            Some(code) => matches!(code, std::borrow::Cow::Borrowed(_)),
            None => false,
        };
        println!("{kind} {lent} {}", matches!(db.code().as_deref(), Some("40P01" | "40001")));
    }
    // A statement that failed is prepared again where its table has since changed.
    let twice = "SELECT v FROM later";
    show(sqlx::query(twice).execute(&pool).await.map(|done| done.rows_affected()));
    sqlx::query("CREATE TABLE later(v INT2)").execute(&pool).await?;
    show(sqlx::query(twice).execute(&pool).await.map(|done| done.rows_affected()));
    let some: Vec<Option<String>> = vec![Some("a".to_string()), None, Some(String::new())];
    show::<Option<String>>(sqlx::query_scalar("SELECT array_to_string($1::TEXT[], ',', '-')").bind(&some).fetch_one(&pool).await);
    show::<Vec<Option<String>>>(sqlx::query_scalar("SELECT $1::TEXT[] || NULL::TEXT").bind(some).fetch_one(&pool).await);
    show::<Vec<Option<String>>>(sqlx::query_scalar("SELECT 1::INT4").fetch_one(&pool).await);
    // A list made in the call that binds it, of one that may be missing.
    for picked in [Some([3_i64, 4].as_slice()), Some(&[]), None] {
        show::<Option<bool>>(sqlx::query_scalar("SELECT 4 = ANY($1)").bind(picked.map(|p| p.to_vec())).fetch_one(&pool).await);
    }
    Ok(())
}
