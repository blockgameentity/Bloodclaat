//! `tokio::sync`'s `mpsc`, `oneshot` and `Mutex` between spawned tasks.

use std::sync::Arc;
use tokio::sync::{Mutex, mpsc, oneshot};

#[tokio::main]
async fn main() {
    let total = Arc::new(Mutex::new(0u32));
    let (tx, mut rx) = mpsc::channel::<u32>(2);
    let mut handles = Vec::new();
    for i in 0..5 {
        let (tx, total) = (tx.clone(), total.clone());
        handles.push(tokio::spawn(async move {
            for k in 0..10 {
                tx.send(i * 100 + k).await.unwrap();
                *total.lock().await += 1;
            }
        }));
    }
    drop(tx);
    let mut sum = 0;
    while let Some(n) = rx.recv().await {
        sum += n;
    }
    for handle in handles {
        handle.await.unwrap();
    }
    println!("{sum} {}", *total.lock().await);

    let (done, waiting) = oneshot::channel::<String>();
    let (out, mut results) = mpsc::unbounded_channel::<u32>();
    let worker = tokio::spawn(async move {
        for n in 0..4 {
            out.send(n * n).unwrap();
        }
        done.send(String::from("done")).unwrap();
    });
    println!("{}", waiting.await.unwrap());
    while let Some(n) = results.recv().await {
        print!("{n} ");
    }
    println!();
    worker.await.unwrap();

    let (dropped, never) = oneshot::channel::<u32>();
    drop(dropped);
    println!("{}", never.await.is_err());
    let (closed, other) = mpsc::channel::<u32>(1);
    drop(other);
    println!("{}", closed.send(1).await.is_err());

    // A `RwLock` shared by tasks: readers beside each other, one writer at a time.
    let kept = Arc::new(tokio::sync::RwLock::new(Vec::new()));
    let mut writers = Vec::new();
    for i in 0..8u32 {
        let kept = kept.clone();
        writers.push(tokio::spawn(async move {
            kept.write().await.push(i);
            kept.read().await.len()
        }));
    }
    for w in writers {
        assert!(w.await.unwrap() > 0);
    }
    let (first, second) = (kept.read().await, kept.read().await);
    println!("{} {}", first.len(), second.iter().sum::<u32>());
}
