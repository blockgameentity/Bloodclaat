//! `uuid::Uuid` bound, read and asked for as a scalar, alone and as an `Option`.
//@ gaps-in: uuid
use sqlx::postgres::PgPoolOptions;
use sqlx::Row;
use uuid::Uuid;

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let url = std::env::var("DATABASE_URL").unwrap_or_default();
    let pool = PgPoolOptions::new().max_connections(1).connect(&url).await?;
    let here: String = sqlx::query_scalar("SHOW data_directory").fetch_one(&pool).await?;
    assert!(here.contains("case-pg."), "not the case's own server: {here}");
    sqlx::query("CREATE TABLE t (id uuid PRIMARY KEY, other uuid, name text)").execute(&pool).await?;
    let id = Uuid::from_bytes([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]);
    sqlx::query("INSERT INTO t VALUES ($1, $2, 'a')").bind(id).bind(None::<Uuid>).execute(&pool).await?;
    sqlx::query("INSERT INTO t VALUES ($1, $2, 'b')").bind(Uuid::nil()).bind(Some(id)).execute(&pool).await?;
    let rows = sqlx::query("SELECT id, other, name, id::text AS shown FROM t ORDER BY id").fetch_all(&pool).await?;
    for row in &rows {
        let a: Uuid = row.get("id");
        let b: Option<Uuid> = row.try_get("other")?;
        let shown: String = row.get("shown");
        println!("{:?} {:?} {shown}", a.as_bytes(), b.map(|b| *b.as_bytes()));
        if let Err(e) = row.try_get::<Uuid, _>("name") {
            println!("{e}");
        }
        if let Err(e) = row.try_get::<String, _>("id") {
            println!("{e}");
        }
    }
    let one: Uuid = sqlx::query_scalar("SELECT id FROM t WHERE other = $1").bind(&id).fetch_one(&pool).await?;
    println!("{:?}", one.as_bytes());
    Ok(())
}
