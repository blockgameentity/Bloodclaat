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

    // A semaphore lets two in at a time; a permit goes back where it is dropped.
    let gate = Arc::new(tokio::sync::Semaphore::new(2));
    let inside = Arc::new(tokio::sync::Mutex::new((0u32, 0u32)));
    let mut all = Vec::new();
    for _ in 0..6 {
        let gate = gate.clone();
        let inside = inside.clone();
        all.push(tokio::spawn(async move {
            let _permit = gate.acquire().await.unwrap();
            {
                let mut now = inside.lock().await;
                now.0 += 1;
                now.1 = now.1.max(now.0);
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
            inside.lock().await.0 -= 1;
        }));
    }
    for t in all {
        t.await.unwrap();
    }
    println!("{} {}", inside.lock().await.1, gate.available_permits());
    let owned = gate.clone().acquire_owned().await.unwrap();
    let held = gate.try_acquire().unwrap();
    match gate.try_acquire() {
        Ok(_) => println!("free"),
        Err(e) => println!("{e} {e:?}"),
    }
    drop(owned);
    println!("{}", gate.available_permits());
    held.forget();
    gate.add_permits(3);
    println!("{}", gate.available_permits());
    let many = gate.try_acquire_many(3).unwrap();
    println!("{}", gate.available_permits());
    drop(many);
    let first = keep(&gate).await;
    println!("{} {}", first.is_some(), gate.available_permits());
    drop(first);
    gate.close();
    println!("{}", gate.is_closed());
    match gate.acquire().await {
        Ok(_) => println!("in"),
        Err(e) => println!("{e} {e:?}"),
    }
    println!("{:?}", gate.try_acquire().err());
    let small = Arc::new(tokio::sync::Semaphore::new(1));
    let taken = small.acquire().await.unwrap();
    let waited = tokio::time::timeout(std::time::Duration::from_millis(20), small.clone().acquire_owned()).await;
    println!("{}", waited.is_err());
    drop(taken);
    let waited = tokio::time::timeout(std::time::Duration::from_secs(20), small.acquire()).await;
    println!("{} {}", waited.is_ok(), small.available_permits());
    drop(waited);
    println!("{}", small.available_permits());
    let busy = Arc::new(tokio::sync::Semaphore::new(1));
    let held = busy.try_acquire().unwrap();
    tokio::select! {
        _ = busy.acquire() => println!("in"),
        _ = tokio::time::sleep(std::time::Duration::from_millis(20)) => println!("busy"),
    }
    drop(held);
    tokio::select! {
        permit = busy.acquire() => println!("{} {}", permit.is_ok(), busy.available_permits()),
        _ = tokio::time::sleep(std::time::Duration::from_secs(20)) => println!("late"),
    }
    println!("{}", busy.available_permits());
    let most = tokio::sync::Semaphore::new(3.min(tokio::sync::Semaphore::MAX_PERMITS));
    println!("{}", most.available_permits());
}

async fn keep(gate: &Arc<tokio::sync::Semaphore>) -> Option<tokio::sync::OwnedSemaphorePermit> {
    gate.clone().acquire_owned().await.ok()
}
