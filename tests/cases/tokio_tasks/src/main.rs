//! `#[tokio::main]`, spawned async blocks and `async fn`s, their handles and `sleep`, with the real tokio.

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

    let name = String::from("parts");
    let sent = tokio::spawn(joined(name, vec![1, 2, 3], seen.clone()));
    let job = tokio::spawn(Job { base: 40 }.run(2));
    println!("{} {}", sent.await.unwrap(), job.await.unwrap());
    println!("{}", seen.load(Ordering::SeqCst));
}

async fn joined(name: String, parts: Vec<u32>, seen: Arc<AtomicU32>) -> u32 {
    tokio::time::sleep(Duration::from_millis(1)).await;
    let sum: u32 = parts.iter().sum();
    seen.fetch_add(sum, Ordering::SeqCst);
    sum + name.len() as u32
}

struct Job {
    base: u32,
}

impl Job {
    async fn run(self, more: u32) -> u32 {
        self.base + more
    }
}
