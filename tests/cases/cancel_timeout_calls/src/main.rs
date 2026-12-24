//! `tokio::time::timeout` round code that waits: the wait that is cancelled leaves every function on
//! the way, which drops what it owns, gives back its guards and permits, and runs no line after it.

use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{mpsc, Mutex, Semaphore};
use tokio::time::{sleep, timeout};

const LONG: Duration = Duration::from_secs(30);
const SHORT: Duration = Duration::from_millis(20);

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

async fn nap(long: Duration) -> u32 {
    let _held = Noisy("nap");
    sleep(long).await;
    println!("woke");
    1
}

async fn write(store: &Store, row: u32, long: Duration) -> usize {
    let _first = Noisy("write");
    let mut rows = store.rows.lock().await;
    let _slot = store.slots.acquire().await.unwrap();
    let _second = Noisy("locked");
    rows.push(row);
    let got = nap(long).await;
    rows.push(got);
    rows.len()
}

async fn checked(long: Duration) -> Result<u32, String> {
    let name = Noisy("checked");
    let got = nap(long).await;
    if got > 0 {
        return Ok(got + name.0.len() as u32);
    }
    Err(String::from("nothing"))
}

async fn inner(long: Duration) -> u32 {
    let _held = Noisy("inner");
    match timeout(SHORT, nap(long)).await {
        Ok(n) => n,
        Err(_) => {
            println!("inner gave up");
            sleep(long).await;
            2
        }
    }
}

async fn drain(mut rx: mpsc::Receiver<String>) -> usize {
    let _held = Noisy("drain");
    let mut seen = Vec::new();
    while let Some(word) = rx.recv().await {
        seen.push(word);
        println!("seen {}", seen.len());
    }
    seen.len()
}

/// A lock no one else can hold.
async fn alone(long: Duration) -> u32 {
    let _held = Noisy("alone");
    let own = Mutex::new(5u32);
    let n = own.lock().await;
    sleep(long).await;
    *n
}

async fn take_lock(store: Arc<Store>) -> u32 {
    let _held = Noisy("taker");
    let rows = store.rows.lock().await;
    rows.len() as u32
}

#[tokio::main]
async fn main() {
    let store = Arc::new(Store { rows: Mutex::new(Vec::new()), slots: Semaphore::new(1) });
    println!("short {}", timeout(SHORT, write(&store, 7, LONG)).await.is_err());
    println!("rows {:?} free {}", *store.rows.lock().await, store.slots.available_permits());
    println!("long {:?}", timeout(LONG, write(&store, 8, SHORT)).await.ok());
    // The same function outside any `timeout`.
    println!("plain {}", write(&store, 9, SHORT).await);

    println!("checked {}", timeout(SHORT, checked(LONG)).await.is_err());
    println!("checked {:?}", timeout(LONG, checked(SHORT)).await.ok());

    // The inner one's time is its own, and the outer one's passes through it.
    println!("inner {:?}", timeout(LONG, inner(Duration::from_millis(60))).await.ok());
    println!("outer {}", timeout(Duration::from_millis(60), inner(LONG)).await.is_err());

    let (tx, rx) = mpsc::channel::<String>(4);
    tx.send(String::from("one")).await.unwrap();
    tx.send(String::from("two")).await.unwrap();
    println!("drained {}", timeout(SHORT, drain(rx)).await.is_err());
    println!("closed {}", tx.send(String::from("three")).await.is_err());

    let held = store.rows.lock().await;
    println!("locked {}", timeout(SHORT, take_lock(store.clone())).await.is_err());
    drop(held);
    println!("unlocked {:?}", timeout(LONG, take_lock(store.clone())).await.ok());
    println!("alone {}", timeout(SHORT, alone(LONG)).await.is_err());
    println!("alone {:?}", timeout(LONG, alone(SHORT)).await.ok());

    let shared = &store;
    let block = timeout(SHORT, async {
        let _held = Noisy("block");
        let n = shared.slots.acquire().await.map_err(|_| "closed")?;
        let got = nap(LONG).await;
        drop(n);
        Ok::<u32, &str>(got)
    })
    .await;
    println!("block {}", block.is_err());
    println!("free {}", store.slots.available_permits());

    let task = tokio::spawn(nap(SHORT));
    println!("task {}", task.await.unwrap());
}
