//! `uuid::Uuid` bound, read and asked for as a scalar, alone and as an `Option`; arrays of one dimension.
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
    let many = vec![id, Uuid::nil()];
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM t WHERE id = ANY($1)").bind(&many).fetch_one(&pool).await?;
    let few: i64 = sqlx::query_scalar("SELECT count(*) FROM t WHERE id = ANY($1)").bind(&many[1..]).fetch_one(&pool).await?;
    let all: Vec<Uuid> = sqlx::query_scalar("SELECT array_agg(id ORDER BY id) FROM t").fetch_one(&pool).await?;
    println!("{n} {few} {:?}", all.iter().map(|u| *u.as_bytes()).collect::<Vec<_>>());
    let none: Vec<Uuid> = Vec::new();
    let row = sqlx::query("SELECT $1::uuid[] AS e, $2 AS n, $3 AS s, $4 AS b, ARRAY[1,NULL]::int8[] AS holes, ARRAY[[1,2],[3,4]]::int4[] AS square, NULL::int4[] AS gone")
        .bind(&none).bind(vec![5i64, -6]).bind(vec![String::from("a b"), String::new()]).bind(vec![true, false])
        .fetch_one(&pool).await?;
    println!("{}", row.get::<Vec<Uuid>, _>("e").len());
    println!("{:?} {:?} {:?}", row.get::<Vec<i64>, _>("n"), row.get::<Vec<String>, _>("s"), row.get::<Vec<bool>, _>("b"));
    for column in ["holes", "square", "gone"] {
        if let Err(e) = row.try_get::<Vec<i32>, _>(column) {
            println!("{e}");
        }
    }
    if let Err(e) = row.try_get::<Vec<i64>, _>("holes") {
        println!("{e}");
    }
    println!("{:?}", row.try_get::<Option<Vec<i32>>, _>("gone").ok());
    Ok(())
}
