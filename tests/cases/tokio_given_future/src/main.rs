//! What a closure given as a parameter answers, awaited by the function that calls it: an async block or an `async fn`'s call.

use std::future::Future;

async fn doubled<F, Fut>(f: F) -> u32
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = u32>,
{
    let n = f().await;
    n * 2
}

async fn three() -> u32 {
    tokio::task::yield_now().await;
    3
}

#[tokio::main]
async fn main() {
    let base = 4;
    println!("{}", doubled(|| async { three().await + base }).await);
    println!("{}", doubled(|| three()).await);
    println!("{}", doubled(move || async move { base }).await);
}
