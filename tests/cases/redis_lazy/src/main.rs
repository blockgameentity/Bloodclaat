//! A `ConnectionManager` made without a connection: the first command makes it, and a server that is
//! not there is told only then.
use std::time::Duration;

use redis::aio::{ConnectionManager, ConnectionManagerConfig};

#[tokio::main]
async fn main() -> Result<(), redis::RedisError> {
    let url = std::env::var("REDIS_URL").unwrap_or_default();
    let own = std::env::var("CASE_REDIS").unwrap_or_default();
    assert!(!own.is_empty() && url == format!("redis+unix://{own}/s"), "not the case's own server");
    let config = || ConnectionManagerConfig::new().set_number_of_retries(0).set_response_timeout(Some(Duration::from_secs(20)));
    let nobody = redis::Client::open(format!("redis+unix://{own}/nobody"))?;
    let mut lost = ConnectionManager::new_lazy_with_config(nobody, config())?;
    println!("made");
    match redis::cmd("PING").query_async::<String>(&mut lost).await {
        Ok(answer) => println!("{answer}"),
        Err(e) => println!("{} {} {}", e.is_timeout(), e.is_connection_dropped(), e.is_connection_refusal()),
    }
    let client = redis::Client::open(url.as_str())?;
    let made = (0..2)
        .map(|_| ConnectionManager::new_lazy_with_config(client.clone(), config()).map_err(|e| format!("not made: {e}")))
        .collect::<Result<Vec<_>, _>>();
    let mut pool = match made {
        Ok(pool) => pool,
        Err(e) => {
            println!("{e}");
            return Ok(());
        }
    };
    redis::cmd("FLUSHALL").query_async::<()>(&mut pool[0]).await?;
    redis::cmd("SET").arg("k").arg("v").query_async::<()>(&mut pool[0]).await?;
    let read: Option<String> = redis::cmd("GET").arg("k").query_async(&mut pool[1]).await?;
    println!("{read:?}");
    Ok(())
}
