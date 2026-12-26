//! Functions the program spawns: their bodies are this crate's, which the program cannot read.

use std::time::Duration;

pub async fn later(ms: u64, n: u32) -> u32 {
    tokio::time::sleep(Duration::from_millis(ms)).await;
    n * 2
}

pub async fn say(n: u32) {
    println!("said {n}");
}

pub fn answer() -> u32 {
    41
}
