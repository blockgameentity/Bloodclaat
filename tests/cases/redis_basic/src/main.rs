//! `redis` over a `ConnectionManager`: commands, typed replies and pipelines.
use redis::aio::ConnectionManager;

#[tokio::main]
async fn main() -> Result<(), redis::RedisError> {
    let url = std::env::var("REDIS_URL").unwrap_or_default();
    let own = std::env::var("CASE_REDIS").unwrap_or_default();
    assert!(!own.is_empty() && url == format!("redis+unix://{own}/s"), "not the case's own server");
    let client = redis::Client::open(url.as_str())?;
    let mut conn = ConnectionManager::new(client).await?;
    let mut other = conn.clone();
    redis::cmd("FLUSHALL").query_async::<()>(&mut conn).await?;
    redis::cmd("SET").arg("name").arg("first").query_async::<()>(&mut conn).await?;
    let name: Option<String> = redis::cmd("GET").arg("name").query_async(&mut conn).await?;
    let missing: Option<String> = redis::cmd("GET").arg("other").query_async(&mut conn).await?;
    println!("{name:?} {missing:?}");
    let count: i64 = redis::cmd("INCR").arg("n").query_async(&mut conn).await?;
    let set: bool = redis::cmd("EXPIRE").arg("n").arg(100_i64).query_async(&mut conn).await?;
    let left: i64 = redis::cmd("TTL").arg("n").query_async(&mut conn).await?;
    println!("{count} {set} {}", left > 90);
    let (a, b): (i64, i64) = redis::pipe()
        .atomic()
        .cmd("INCR")
        .arg("n")
        .cmd("INCR")
        .arg("n")
        .query_async(&mut conn)
        .await?;
    println!("{a} {b}");
    let mut pipe = redis::pipe();
    for member in ["a", "b", "c"] {
        pipe.cmd("SADD").arg("set").arg(member).ignore();
    }
    pipe.query_async::<()>(&mut conn).await?;
    let size: u64 = redis::cmd("SCARD").arg("set").query_async(&mut conn).await?;
    let mut all: Vec<String> = redis::cmd("SMEMBERS").arg("set").query_async(&mut conn).await?;
    all.sort();
    println!("{size} {all:?}");
    let gone: u64 = redis::cmd("DEL").arg("name").arg("n").arg("set").query_async(&mut conn).await?;
    println!("{gone}");
    let wrong: Result<i64, redis::RedisError> = redis::cmd("NOSUCH").query_async(&mut conn).await;
    println!("{}", wrong.is_err());
    let after: String = redis::cmd("PING").query_async(&mut other).await?;
    println!("{after}");
    Ok(())
}
