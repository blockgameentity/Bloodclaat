//! `select!` with one arm that waits itself: the other arms end it where it stands, with what it
//! holds dropped and given back, and it wins when it is done first.

use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{mpsc, oneshot, Mutex, Semaphore};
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
    nap(long).await;
    rows.len()
}

/// A step of work that waits, ended by any message.
async fn tick() {
    sleep(Duration::from_micros(200)).await;
}

#[tokio::main]
async fn main() {
    let store = Arc::new(Store { rows: Mutex::new(Vec::new()), slots: Semaphore::new(1) });
    let (stop, mut stopped) = mpsc::channel::<u32>(4);

    // The time wins: what `write` holds is given back.
    tokio::select! {
        n = write(&store, 1, LONG) => println!("wrote {n}"),
        _ = sleep(SHORT) => println!("gave up"),
    }
    println!("free {}", store.slots.available_permits());

    // `write` wins.
    tokio::select! {
        n = write(&store, 2, SHORT) => println!("wrote {n}"),
        _ = sleep(LONG) => println!("gave up"),
    }

    // A message ends it, and is the arm's.
    let sender = stop.clone();
    let task = tokio::spawn(async move {
        sleep(SHORT).await;
        sender.send(9).await.unwrap();
    });
    tokio::select! {
        biased;
        Some(v) = stopped.recv() => println!("stopped {v}"),
        n = write(&store, 3, LONG) => println!("wrote {n}"),
    }
    task.await.unwrap();

    // What is there already wins before the first arm runs.
    stop.send(4).await.unwrap();
    tokio::select! {
        biased;
        Some(v) = stopped.recv() => println!("stopped {v}"),
        n = write(&store, 5, LONG) => println!("wrote {n}"),
    }

    // A disabled arm that waits is not run, and a channel that closes leaves the other to finish.
    let (done, wait) = oneshot::channel::<u32>();
    drop(done);
    let on = false;
    tokio::select! {
        n = write(&store, 6, LONG), if on => println!("wrote {n}"),
        _ = sleep(SHORT) => println!("only the time"),
    }
    tokio::select! {
        Ok(v) = wait => println!("told {v}"),
        n = write(&store, 7, SHORT) => println!("wrote {n}"),
    }

    // A block as the arm, and a `timeout` round the whole `select!`.
    let shared = &store;
    let outer = timeout(SHORT, async {
        let _outer = Noisy("outer");
        tokio::select! {
            n = async { write(shared, 8, LONG).await } => println!("wrote {n}"),
            _ = sleep(LONG) => println!("gave up"),
        }
    })
    .await;
    println!("outer {}", outer.is_err());
    println!("rows {:?} free {}", *store.rows.lock().await, store.slots.available_permits());

    // Two thousand messages against work that keeps being ended: none lost, none taken twice.
    let (many, mut taken) = mpsc::channel::<u32>(1);
    let producer = tokio::spawn(async move {
        for i in 0..2000 {
            many.send(i).await.unwrap();
        }
    });
    let (mut sum, mut seen) = (0u64, 0);
    loop {
        tokio::select! {
            v = taken.recv() => match v {
                Some(v) => {
                    sum += v as u64;
                    seen += 1;
                }
                None => break,
            },
            _ = tick() => {}
        }
    }
    producer.await.unwrap();
    println!("{seen} {sum}");
}
