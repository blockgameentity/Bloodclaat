//! `?` and `map_err` from `redis::RedisError` to an error of the program's own, with no server.

#[derive(Debug)]
enum Mine {
    Lost,
}

impl From<redis::RedisError> for Mine {
    fn from(_: redis::RedisError) -> Self {
        Mine::Lost
    }
}

fn mapped(url: &str) -> Result<(), Mine> {
    redis::Client::open(url).map(|_| ()).map_err(Mine::from)
}

fn asked(url: &str) -> Result<(), Mine> {
    redis::Client::open(url)?;
    Ok(())
}

#[tokio::main]
async fn main() {
    println!("{:?} {:?}", mapped("nonsense"), mapped("redis://localhost"));
    println!("{:?} {:?}", asked("nonsense"), asked("redis://localhost"));
}
