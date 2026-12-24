//! `abort()` of a task: it ends at the wait it is in, with what it holds dropped and given back,
//! and its handle answers that it was cancelled.

use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{mpsc, Mutex, Semaphore};
use tokio::time::{sleep, timeout};

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Store {
    rows: Mutex<Vec<u32>>,
    slots: Semaphore,
}

const SHORT: Duration = Duration::from_millis(30);
const LONG: Duration = Duration::from_millis(600);

async fn write(store: Arc<Store>, row: u32, long: Duration) -> usize {
    let _first = Noisy("write");
    let mut rows = store.rows.lock().await;
    let _slot = store.slots.acquire().await.unwrap();
    let _second = Noisy("locked");
    rows.push(row);
    sleep(long).await;
    rows.len()
}

#[tokio::main]
async fn main() {
    let store = Arc::new(Store { rows: Mutex::new(Vec::new()), slots: Semaphore::new(1) });

    let task = tokio::spawn(write(store.clone(), 1, LONG));
    sleep(SHORT).await;
    task.abort();
    match task.await {
        Ok(n) => println!("wrote {n}"),
        Err(e) => println!("cancelled {}", e.is_cancelled()),
    }
    println!("free {}", store.slots.available_permits());

    // Aborted after it is done: the value is still there.
    let task = tokio::spawn(write(store.clone(), 2, SHORT));
    sleep(LONG).await;
    task.abort();
    println!("wrote {:?}", task.await.ok());

    // A block that waits for a message no one sends.
    let (tx, mut rx) = mpsc::channel::<u32>(1);
    let waiting = tokio::spawn(async move {
        let _held = Noisy("waiting");
        while let Some(v) = rx.recv().await {
            println!("got {v}");
        }
    });
    tx.send(5).await.unwrap();
    sleep(SHORT).await;
    waiting.abort();
    println!("ended {}", timeout(LONG, waiting).await.is_ok());
    println!("closed {}", tx.send(6).await.is_err());
    println!("rows {:?} free {}", *store.rows.lock().await, store.slots.available_permits());
}
