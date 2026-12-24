//! `tokio::sync::broadcast`: every receiver hears every message, and one that falls behind is told.

use std::time::Duration;
use tokio::sync::broadcast;
use tokio::sync::broadcast::error::{RecvError, TryRecvError};

#[derive(Clone, Debug)]
struct Event {
    name: String,
    at: u32,
}

#[tokio::main]
async fn main() {
    let (tx, mut first) = broadcast::channel::<Event>(4);
    let mut second = tx.subscribe();
    let heard = tokio::spawn(async move {
        let mut all = Vec::new();
        while let Ok(event) = second.recv().await {
            all.push(format!("{}{}", event.name, event.at));
        }
        all.join(" ")
    });
    for at in 0..3 {
        println!("{}", tx.send(Event { name: "e".into(), at }).unwrap());
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    println!("{}", tx.receiver_count());
    for _ in 0..3 {
        println!("{:?}", first.recv().await.unwrap());
    }
    match first.try_recv() {
        Err(TryRecvError::Empty) => println!("empty"),
        other => println!("{other:?}"),
    }
    drop(tx);
    match first.recv().await {
        Err(RecvError::Closed) => println!("closed"),
        other => println!("{other:?}"),
    }
    println!("{}", heard.await.unwrap());

    // A receiver that falls behind loses the oldest, and is told how many.
    let (tx, mut slow) = broadcast::channel::<u32>(4);
    let other = tx.clone();
    for i in 0..10 {
        other.send(i).unwrap();
    }
    println!("{}", slow.len());
    loop {
        match slow.recv().await {
            Ok(v) => println!("got {v}"),
            Err(RecvError::Lagged(n)) => println!("lagged {n}"),
            Err(RecvError::Closed) => break,
        }
        if slow.is_empty() {
            break;
        }
    }
    let mut late = slow.resubscribe();
    tx.send(11).unwrap();
    tokio::select! {
        got = late.recv() => println!("{}", got.unwrap()),
        _ = tokio::time::sleep(Duration::from_secs(20)) => println!("late"),
    }
    drop((slow, late));
    match other.send(12) {
        Ok(n) => println!("{n}"),
        Err(e) => println!("nobody: {e}"),
    }
}
