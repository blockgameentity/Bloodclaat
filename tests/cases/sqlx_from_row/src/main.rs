//! A derived `FromRow`, with a renamed field and a flattened struct.
use sqlx::postgres::PgPoolOptions;

#[derive(Debug, sqlx::FromRow)]
struct Who {
    id: i64,
    #[sqlx(rename = "title")]
    name: Option<String>,
}

#[derive(Debug, sqlx::FromRow)]
struct Row {
    #[sqlx(flatten)]
    who: Who,
    size: i32,
}

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let url = std::env::var("DATABASE_URL").unwrap_or_default();
    let pool = PgPoolOptions::new().max_connections(1).connect(&url).await?;
    let here: (String,) = sqlx::query_as("SHOW data_directory").fetch_one(&pool).await?;
    assert!(here.0.contains("case-pg."), "not the case's own server: {}", here.0);
    sqlx::query("CREATE TABLE t (id int8, title text, size int4)").execute(&pool).await?;
    sqlx::query("INSERT INTO t VALUES (1, 'a', 10), (2, NULL, 20)").execute(&pool).await?;
    let all: Vec<Row> = sqlx::query_as("SELECT id, title, size FROM t ORDER BY id").fetch_all(&pool).await?;
    println!("{all:?}");
    let one = sqlx::query_as::<_, Who>("SELECT * FROM t WHERE id = $1").bind(2i64).fetch_optional(&pool).await?;
    println!("{one:?}");
    let missing: Result<Row, _> = sqlx::query_as("SELECT id, size FROM t").fetch_one(&pool).await;
    println!("{}", missing.unwrap_err());
    Ok(())
}
