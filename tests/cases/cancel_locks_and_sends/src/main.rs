//! A `timeout` round a `RwLock` and round a send that waits for room, directly and in an `async fn`.

use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{RwLock, mpsc};
use tokio::time::timeout;

struct Loud(u32);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

async fn read(lock: Arc<RwLock<u32>>) -> u32 {
    let _held = Loud(1);
    let got = lock.read().await;
    *got
}

async fn send(tx: mpsc::Sender<u32>, n: u32) -> bool {
    let _held = Loud(2);
    tx.send(n).await.is_ok()
}

#[tokio::main]
async fn main() {
    let short = Duration::from_millis(50);
    let lock = Arc::new(RwLock::new(5));
    println!("{}", timeout(short, read(lock.clone())).await.is_ok());
    let writing = lock.write().await;
    println!("{}", timeout(short, read(lock.clone())).await.is_ok());
    {
        let got = timeout(short, lock.write()).await;
        println!("{}", got.is_ok());
    }
    drop(writing);
    {
        let got = timeout(short, lock.write()).await;
        println!("{}", got.is_ok());
    }

    let (tx, mut rx) = mpsc::channel::<u32>(1);
    println!("{}", timeout(short, tx.send(10)).await.is_ok());
    println!("{}", timeout(short, tx.send(11)).await.is_ok());
    println!("{}", timeout(short, send(tx.clone(), 12)).await.is_ok());
    let first = rx.recv().await;
    match first {
        Some(n) => println!("{n}"),
        None => println!("none"),
    }
    println!("{}", timeout(short, send(tx.clone(), 13)).await.is_ok());
    drop(rx);
    println!("end");
}
