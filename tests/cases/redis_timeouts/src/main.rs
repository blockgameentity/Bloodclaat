//! A `ConnectionManager`'s timeouts: the reply that is too long in coming, the write that still
//! lands, a longer limit that is waited out, and the errors of a server that is not there.
use std::time::Duration;

use redis::aio::{ConnectionManager, ConnectionManagerConfig};

#[tokio::main]
async fn main() -> Result<(), redis::RedisError> {
    let url = std::env::var("REDIS_URL").unwrap_or_default();
    let own = std::env::var("CASE_REDIS").unwrap_or_default();
    assert!(!own.is_empty() && url == format!("redis+unix://{own}/s"), "not the case's own server");
    let client = redis::Client::open(url.as_str())?;
    let config = ConnectionManagerConfig::new()
        .set_connection_timeout(Some(Duration::from_secs(5)))
        .set_response_timeout(Some(Duration::from_secs(20)));
    let mut patient = ConnectionManager::new_with_config(redis::Client::open(url.as_str())?, config).await?;
    let mut conn = ConnectionManager::new(client).await?;
    redis::cmd("FLUSHALL").query_async::<()>(&mut conn).await?;

    redis::cmd("CLIENT").arg("PAUSE").arg(15000).arg("WRITE").query_async::<()>(&mut patient).await?;
    match redis::cmd("SET").arg("k").arg("late").query_async::<()>(&mut conn).await {
        Ok(()) => println!("written"),
        Err(e) => println!("{} {} {}", e.is_timeout(), e.is_connection_dropped(), e.is_connection_refusal()),
    }
    redis::cmd("CLIENT").arg("UNPAUSE").query_async::<()>(&mut patient).await?;
    let held: Option<String> = redis::cmd("GET").arg("k").query_async(&mut conn).await?;
    println!("{held:?}");

    let waited: Option<Vec<String>> = redis::cmd("BLPOP").arg("empty").arg(1).query_async(&mut patient).await?;
    println!("{waited:?}");
    let wrong: Result<(), redis::RedisError> = redis::cmd("INCR").arg("k").query_async(&mut conn).await;
    match wrong {
        Ok(()) => println!("counted"),
        Err(e) => println!("{} {}", e.is_timeout(), e.is_connection_dropped()),
    }

    let nobody = redis::Client::open(format!("redis+unix://{own}/nobody"))?;
    match ConnectionManager::new_with_config(nobody, ConnectionManagerConfig::new().set_number_of_retries(0)).await {
        Ok(_) => println!("connected"),
        Err(e) => println!("{} {} {}", e.is_timeout(), e.is_connection_dropped(), e.is_connection_refusal()),
    }
    Ok(())
}
