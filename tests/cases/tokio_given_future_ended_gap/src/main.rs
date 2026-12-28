//@ gap: a wait under a `timeout` for a future that a closure it is given makes
//! A function that awaits what a closure it is given answers, ended by a `timeout` while it waits.

use std::future::Future;
use std::time::Duration;
use tokio::time::{sleep, timeout};

async fn doubled<F, Fut>(f: F) -> u32
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = u32>,
{
    f().await * 2
}

#[tokio::main]
async fn main() {
    let slow = timeout(
        Duration::from_millis(20),
        doubled(|| async {
            sleep(Duration::from_millis(500)).await;
            println!("never said");
            1
        }),
    )
    .await;
    println!("{}", slow.is_err());
}
