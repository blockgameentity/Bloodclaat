//! `redis`'s `AsyncCommands`, the same commands on a pipeline, lists as arguments, and `Script`.
use redis::AsyncCommands;
use redis::aio::ConnectionManager;

const SET_IF_LATER: &str = "local held = tonumber(redis.call('GET', KEYS[1]) or '0')
if tonumber(ARGV[1]) <= held then return 0 end
redis.call('SET', KEYS[1], ARGV[1], 'EX', ARGV[2])
return 1";

async fn members(mut connection: ConnectionManager, key: &str) -> Result<Vec<String>, redis::RedisError> {
    let mut all: Vec<String> = connection.smembers(key).await?;
    all.sort();
    Ok(all)
}

async fn later(connection: &mut ConnectionManager, key: &str, value: i64) -> Result<bool, redis::RedisError> {
    let written: i64 = redis::Script::new(SET_IF_LATER)
        .key(key)
        .arg(value)
        .arg(60_u64)
        .invoke_async(connection)
        .await?;
    Ok(written == 1)
}

#[tokio::main]
async fn main() -> Result<(), redis::RedisError> {
    let url = std::env::var("REDIS_URL").unwrap_or_default();
    let own = std::env::var("CASE_REDIS").unwrap_or_default();
    assert!(!own.is_empty() && url == format!("redis+unix://{own}/s"), "not the case's own server");
    let client = redis::Client::open(url.as_str())?;
    let mut conn = ConnectionManager::new(client).await?;
    redis::cmd("FLUSHALL").query_async::<()>(&mut conn).await?;

    let () = conn.set_ex("token", "abc", 100).await?;
    let token: Option<String> = conn.get("token").await?;
    let left: i64 = conn.ttl("token").await?;
    println!("{token:?} {}", left > 90 && left <= 100);

    let roster = vec![String::from("ann"), String::from("bo"), String::from("cy")];
    let added: i64 = conn.sadd("room", &roster).await?;
    let again: i64 = conn.sadd("room", "ann").await?;
    let size: u64 = conn.scard("room").await?;
    println!("{added} {again} {size} {:?}", members(conn.clone(), "room").await?);

    let mut pipe = redis::pipe();
    pipe.del("room");
    pipe.sadd("room", &roster[1..]).ignore();
    pipe.expire("room", 60).ignore();
    pipe.query_async::<()>(&mut conn).await?;
    println!("{:?}", members(conn.clone(), "room").await?);

    let (new, set): (i64, i64) = redis::pipe()
        .sadd("room", "di")
        .expire("room", 60)
        .query_async(&mut conn)
        .await?;
    println!("{new} {set}");

    let gone: u64 = conn.del(vec![String::from("room"), String::from("token"), String::from("none")]).await?;
    let heard: u64 = conn.publish("nobody", "hello").await?;
    println!("{gone} {heard}");

    let first = later(&mut conn, "cut", 5).await?;
    let older = later(&mut conn, "cut", 3).await?;
    let newer = later(&mut conn, "cut", 9).await?;
    let cut: Option<String> = conn.get("cut").await?;
    println!("{first} {older} {newer} {cut:?}");
    let taken: Option<String> = redis::cmd("GETDEL").arg("cut").query_async(&mut conn).await?;
    let after: bool = conn.exists("cut").await?;
    println!("{taken:?} {after}");
    Ok(())
}
