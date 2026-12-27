//! `migrate!` as a static: what it embeds, what `run` leaves in the database and in its own table, and each way it
//! refuses a database that does not fit.
use sqlx::PgPool;
use sqlx::migrate::{MigrateError, Migrator};
use sqlx::postgres::PgPoolOptions;

pub static MIGRATOR: Migrator = sqlx::migrate!("./migrations");
static BROKEN: Migrator = sqlx::migrate!("./broken");

type Applied = (i64, String, bool, String, bool);

async fn applied(pool: &PgPool) -> Result<(), sqlx::Error> {
    let rows: Vec<Applied> = sqlx::query_as(
        "SELECT version, description, success, encode(checksum, 'hex'), execution_time > 0 FROM _sqlx_migrations ORDER BY version",
    )
    .fetch_all(pool)
    .await?;
    for (version, description, success, checksum, timed) in rows {
        println!("  {version} {description:?} {success} {} {timed}", &checksum[..16]);
    }
    let people: Vec<(String, Option<i32>)> = sqlx::query_as("SELECT name, age FROM people ORDER BY id").fetch_all(pool).await?;
    println!("  {people:?}");
    Ok(())
}

async fn run(pool: &PgPool) -> Result<usize, MigrateError> {
    MIGRATOR.run(pool).await?;
    Ok(MIGRATOR.migrations.len())
}

fn said(what: &str, got: Result<(), MigrateError>) {
    match got {
        Ok(()) => println!("{what}: done"),
        Err(MigrateError::VersionMismatch(v)) => println!("{what}: {v} was changed"),
        Err(e) => println!("{what}: {e}"),
    }
}

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let url = std::env::var("DATABASE_URL").unwrap_or_default();
    // One connection: `run` leaves its lock on the one it failed on, and another would wait for that.
    let pool = PgPoolOptions::new().max_connections(1).connect(&url).await?;
    let own = std::env::var("CASE_PG").unwrap_or_default();
    let data: String = sqlx::query_scalar("SELECT current_setting('data_directory')").fetch_one(&pool).await?;
    assert!(!own.is_empty() && data.starts_with(&own), "not the case's own server");

    println!("{} {}", MIGRATOR.migrations.len(), BROKEN.migrations.len());
    for m in MIGRATOR.iter() {
        println!("{} {} {} {}", m.version, m.description, m.sql.len(), m.checksum.len());
    }
    println!("{} {}", MIGRATOR.version_exists(2), MIGRATOR.version_exists(3));
    println!("first run: {:?}", run(&pool).await.ok());
    applied(&pool).await?;
    said("again", MIGRATOR.run(&pool).await);

    said("broken", BROKEN.run(&pool).await);
    let half: bool = sqlx::query_scalar("SELECT to_regclass('half') IS NOT NULL").fetch_one(&pool).await?;
    println!("half is there: {half}");
    applied(&pool).await?;

    sqlx::query("UPDATE _sqlx_migrations SET checksum = '\\x00' WHERE version = 2").execute(&pool).await?;
    said("edited", MIGRATOR.run(&pool).await);
    sqlx::query("UPDATE _sqlx_migrations SET success = false WHERE version = 1").execute(&pool).await?;
    said("dirty", MIGRATOR.run(&pool).await);
    sqlx::query("DELETE FROM _sqlx_migrations").execute(&pool).await?;
    sqlx::query("INSERT INTO _sqlx_migrations VALUES (5, 'other', now(), true, '\\x01', 1)").execute(&pool).await?;
    said("missing", MIGRATOR.run(&pool).await);
    sqlx::query("DROP TABLE _sqlx_migrations, people").execute(&pool).await?;
    let mut conn = pool.acquire().await?;
    said("on a connection", MIGRATOR.run(&mut *conn).await);
    drop(conn);
    applied(&pool).await?;
    let held: i64 = sqlx::query_scalar("SELECT count(*) FROM pg_locks WHERE locktype = 'advisory'").fetch_one(&pool).await?;
    println!("locks held: {}", held > 0);
    Ok(())
}
