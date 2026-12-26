//! The text of a `RedisError`, of the server, of a pipeline and a transaction, of a reply of another
//! type and of a server that is not there; and the replies `redis` reads as another type than they
//! came in. The version is pinned: later ones read some of these replies otherwise.
use redis::aio::{ConnectionManager, ConnectionManagerConfig};
use redis::RedisError;

fn told(error: RedisError) {
    println!("{error} {error:?}");
    println!("{} {} {}", error.is_connection_dropped(), error.is_connection_refusal(), error.is_timeout());
}

macro_rules! run {
    ($conn:expr, $of:ty, $words:expr) => {{
        let words: &[&str] = &$words;
        let mut cmd = redis::cmd(words[0]);
        for word in &words[1..] {
            cmd.arg(*word);
        }
        let answer: Result<$of, RedisError> = cmd.query_async($conn).await;
        match answer {
            Ok(value) => println!("{value:?}"),
            Err(error) => told(error),
        }
    }};
}

#[tokio::main]
async fn main() -> Result<(), RedisError> {
    let url = std::env::var("REDIS_URL").unwrap_or_default();
    let own = std::env::var("CASE_REDIS").unwrap_or_default();
    assert!(!own.is_empty() && url == format!("redis+unix://{own}/s"), "not the case's own server");
    let mut conn = ConnectionManager::new(redis::Client::open(url.as_str())?).await?;
    let conn = &mut conn;
    run!(conn, String, ["FLUSHALL"]);

    run!(conn, i64, ["NOSUCH"]);
    run!(conn, i64, ["SADD", "room", "a"]);
    run!(conn, Option<String>, ["GET", "room"]);
    run!(conn, i64, ["EVALSHA", "ffffffffffffffffffffffffffffffffffffffff", "0"]);
    run!(conn, i64, ["SCRIPT", "KILL"]);

    run!(conn, String, ["SET", "word", "sm\u{f8}r \"x\""]);
    run!(conn, i64, ["GET", "word"]);
    run!(conn, u64, ["GET", "none"]);
    run!(conn, bool, ["GET", "word"]);
    run!(conn, Vec<String>, ["GET", "word"]);
    run!(conn, Vec<String>, ["SCARD", "room"]);
    run!(conn, String, ["SMEMBERS", "room"]);
    run!(conn, String, ["DECR", "less"]);
    run!(conn, i64, ["DECR", "less"]);
    run!(conn, u64, ["GET", "less"]);
    run!(conn, i64, ["GET", "less"]);
    run!(conn, bool, ["EVAL", "return '1'", "0"]);
    run!(conn, String, ["EVAL", "return 'a\\255'", "0"]);
    run!(conn, i64, ["EVAL", "return '\\255'", "0"]);
    run!(conn, Vec<i64>, ["EVAL", "return {1, {2, 'x'}}", "0"]);

    let mut pipe = redis::pipe();
    pipe.cmd("INCR").arg("n").cmd("INCR").arg("room").ignore().cmd("NOSUCH");
    if let Err(error) = pipe.query_async::<()>(conn).await {
        told(error);
    }
    let one: Result<(i64, i64), RedisError> = redis::pipe().cmd("INCR").arg("n").cmd("INCR").arg("word").query_async(conn).await;
    if let Err(error) = one {
        told(error);
    }
    let early: Result<(i64, i64), RedisError> = redis::pipe().atomic().cmd("INCR").arg("n").cmd("NOSUCH").query_async(conn).await;
    if let Err(error) = early {
        told(error);
    }
    let late: Result<(i64, i64), RedisError> = redis::pipe().atomic().cmd("INCR").arg("n").cmd("INCR").arg("room").query_async(conn).await;
    if let Err(error) = late {
        told(error);
    }
    let three: Result<(i64, i64), RedisError> = redis::cmd("EVAL").arg("return {1, 2, 3}").arg(0).query_async(conn).await;
    if let Err(error) = three {
        told(error);
    }

    let config = ConnectionManagerConfig::new().set_number_of_retries(0);
    let nowhere = redis::Client::open(format!("redis+unix://{own}/none").as_str())?;
    if let Err(error) = ConnectionManager::new_with_config(nowhere, config).await {
        told(error);
    }
    if let Err(error) = redis::Client::open("nonsense") {
        told(error);
    }
    run!(conn, String, ["QUIT"]);
    // The server has hung up before the next command goes out.
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    run!(conn, String, ["PING"]);
    Ok(())
}
