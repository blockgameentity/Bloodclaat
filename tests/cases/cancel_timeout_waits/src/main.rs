//! `tokio::time::timeout` round each wait the runtime can give up: what wins, and what a wait that
//! gave up leaves behind.

use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{broadcast, watch, Mutex, Notify, Semaphore};
use tokio::time::{interval, sleep, timeout};

const LONG: Duration = Duration::from_secs(30);
const SHORT: Duration = Duration::from_millis(20);

#[tokio::main]
async fn main() {
    println!("sleep {} {}", timeout(SHORT, sleep(LONG)).await.is_err(), timeout(LONG, sleep(SHORT)).await.is_ok());

    let ready = Arc::new(Notify::new());
    println!("notify {}", timeout(SHORT, ready.notified()).await.is_err());
    // The wait that gave up took nothing: the permit stored now is the next wait's.
    ready.notify_one();
    println!("notified {}", timeout(SHORT, ready.notified()).await.is_ok());
    println!("spent {}", timeout(SHORT, ready.notified()).await.is_err());

    let (tx, mut rx) = watch::channel(1u32);
    println!("unchanged {}", timeout(SHORT, rx.changed()).await.is_err());
    tx.send(2).unwrap();
    println!("changed {:?}", timeout(LONG, rx.changed()).await.map(|r| r.is_ok()).ok());
    println!("now {}", *rx.borrow());
    drop(tx);
    println!("closed {:?}", timeout(LONG, rx.changed()).await.map(|r| r.is_err()).ok());

    let (send, mut hear) = broadcast::channel::<String>(4);
    println!("silent {}", timeout(SHORT, hear.recv()).await.is_err());
    send.send(String::from("said")).unwrap();
    match timeout(LONG, hear.recv()).await {
        Ok(Ok(said)) => println!("{said}"),
        other => println!("other {}", other.is_err()),
    }

    let mut ticks = interval(Duration::from_millis(200));
    println!("first {}", timeout(SHORT, ticks.tick()).await.is_ok());
    println!("early {}", timeout(SHORT, ticks.tick()).await.is_err());
    println!("second {}", timeout(LONG, ticks.tick()).await.is_ok());

    let turns = Semaphore::new(3);
    let held = turns.acquire_many(2).await.unwrap();
    println!("full {}", timeout(SHORT, turns.acquire_many(2)).await.is_err());
    println!("one {}", timeout(SHORT, turns.acquire()).await.is_ok());
    drop(held);
    let both = timeout(LONG, turns.acquire_many(3)).await.unwrap().unwrap();
    println!("free {}", turns.available_permits());
    drop(both);
    println!("back {}", turns.available_permits());

    let kept = Arc::new(Mutex::new(0u32));
    let other = Arc::clone(&kept);
    let mut worker = tokio::spawn(async move {
        sleep(Duration::from_millis(100)).await;
        *other.lock().await += 1;
        7u32
    });
    println!("running {}", timeout(SHORT, &mut worker).await.is_err());
    println!("done {:?}", timeout(LONG, worker).await.map(|r| r.unwrap()).ok());
    println!("count {}", *kept.lock().await);
}
