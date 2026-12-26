//! The kind of a `RedisError`, matched on, compared and printed, for errors of the server, of a
//! pipeline and a transaction, of a reply of another type and of a server that is not there.
use redis::aio::{ConnectionManager, ConnectionManagerConfig};
use redis::{ErrorKind, RedisError, ServerErrorKind};

#[derive(Debug)]
enum Fault {
    Away(String),
    Refused(String),
    Unread(String),
}

/// Every kind there is, and an arm for those to come.
fn grave(kind: ServerErrorKind) -> &'static str {
    match kind {
        ServerErrorKind::ResponseError | ServerErrorKind::NoPerm => "ours",
        ServerErrorKind::BusyLoading | ServerErrorKind::TryAgain | ServerErrorKind::ClusterDown | ServerErrorKind::MasterDown => "later",
        ServerErrorKind::Moved | ServerErrorKind::Ask | ServerErrorKind::CrossSlot => "elsewhere",
        ServerErrorKind::ReadOnly | ServerErrorKind::ExecAbort | ServerErrorKind::NoScript => "refused",
        ServerErrorKind::NotBusy | ServerErrorKind::NoSub => "idle",
        _ => "new",
    }
}

impl From<RedisError> for Fault {
    fn from(error: RedisError) -> Self {
        if error.is_connection_dropped() || error.is_connection_refusal() || error.is_timeout() {
            return Self::Away(error.to_string());
        }
        match error.kind() {
            ErrorKind::Io | ErrorKind::Client | ErrorKind::AuthenticationFailed => Self::Away(error.to_string()),
            ErrorKind::Server(kind) => match kind {
                ServerErrorKind::ResponseError | ServerErrorKind::NoPerm => Self::Refused(error.to_string()),
                ServerErrorKind::BusyLoading | ServerErrorKind::TryAgain => Self::Away(error.to_string()),
                _ => Self::Refused(format!("{kind:?}")),
            },
            ErrorKind::Parse | ErrorKind::UnexpectedReturnType => Self::Unread(error.to_string()),
            _ => Self::Refused(error.to_string()),
        }
    }
}

fn told(error: RedisError) {
    let kind = error.kind();
    println!("{kind:?} {error} {error:?} {}", kind == ErrorKind::Server(ServerErrorKind::ResponseError));
    println!("{:?}", Fault::from(error));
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
    println!("{} {} {}", grave(ServerErrorKind::NoPerm), grave(ServerErrorKind::Ask), grave(ServerErrorKind::NoSub));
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

    run!(conn, bool, ["GET", "none"]);
    run!(conn, Vec<String>, ["SCARD", "room"]);

    run!(conn, u64, ["DECR", "less"]);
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
    Ok(())
}
