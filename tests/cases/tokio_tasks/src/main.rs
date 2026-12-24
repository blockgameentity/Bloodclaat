//! `#[tokio::main]`, spawned async blocks, their handles and `sleep`, with the real tokio.

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

async fn square(x: u32) -> u32 {
    tokio::time::sleep(Duration::from_millis(5)).await;
    x * x
}

#[tokio::main]
async fn main() {
    let seen = Arc::new(AtomicU32::new(0));
    let mut handles = Vec::new();
    for i in 0..8 {
        let seen = seen.clone();
        handles.push(tokio::spawn(async move {
            seen.fetch_add(1, Ordering::SeqCst);
            square(i).await
        }));
    }
    let mut sum = 0;
    for handle in handles {
        sum += handle.await.unwrap();
    }
    println!("{sum} {}", seen.load(Ordering::SeqCst));
    let base = 3;
    let one = tokio::spawn(async move { square(base).await + 1 });
    println!("{}", one.await.expect("the task"));
}
