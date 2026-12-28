//! `tokio::sync::watch`: one value, which every receiver looks at and is told of changes to.

use std::time::Duration;
use tokio::sync::watch;

#[derive(Clone, Debug)]
struct Config {
    name: String,
    round: u32,
}

#[tokio::main]
async fn main() {
    let (tx, mut rx) = watch::channel(Config { name: "start".into(), round: 0 });
    println!("{}", rx.borrow().name);
    println!("{}", rx.has_changed().unwrap());
    tx.send(Config { name: "one".into(), round: 1 }).unwrap();
    println!("{}", rx.has_changed().unwrap());
    let now = rx.borrow_and_update().clone();
    println!("{} {} {}", now.name, now.round, rx.has_changed().unwrap());

    let mut other = tx.subscribe();
    println!("{}", tx.receiver_count());
    let watcher = tokio::spawn(async move {
        let mut seen = Vec::new();
        while other.changed().await.is_ok() {
            seen.push(other.borrow_and_update().round);
        }
        seen
    });
    // A receiver that comes late sees only the newest value, so each has the time a busy machine needs.
    for round in 2..5 {
        tokio::time::sleep(Duration::from_millis(100)).await;
        tx.send_modify(|c| c.round = round);
    }
    tokio::time::sleep(Duration::from_millis(100)).await;
    let old = tx.send_replace(Config { name: "last".into(), round: 9 });
    println!("{} {}", old.name, old.round);
    rx.changed().await.unwrap();
    println!("{}", rx.borrow().name);
    tokio::select! {
        _ = rx.changed() => println!("changed"),
        _ = tokio::time::sleep(Duration::from_millis(20)) => println!("quiet"),
    }
    tokio::time::sleep(Duration::from_millis(100)).await;
    drop(tx);
    println!("{:?}", watcher.await.unwrap());
    match rx.changed().await {
        Ok(()) => println!("changed"),
        Err(e) => println!("{e}"),
    }
    println!("{:?}", rx.borrow().round);

    let (number, gone) = watch::channel(1u64);
    println!("{}", *gone.borrow() + 1);
    drop(gone);
    println!("{}", number.is_closed());
    match number.send(2) {
        Ok(()) => println!("sent"),
        Err(e) => println!("{e}"),
    }
}
