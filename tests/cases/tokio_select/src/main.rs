//! `tokio::select!` of receives and sleeps: guards, patterns that disable an arm, `else`, `biased`,
//! and no message lost by the arm that does not win.

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;
use tokio::sync::{mpsc, oneshot};
use tokio::time::{sleep, timeout};

#[tokio::main]
async fn main() {
    let (tx, mut rx) = mpsc::channel::<u32>(2);
    let (done, mut stop) = oneshot::channel::<u32>();
    tx.send(1).await.unwrap();
    let mut n = 0;
    loop {
        tokio::select! {
            biased;
            Some(v) = rx.recv(), if n < 5 => n += v,
            r = &mut stop => break,
            _ = sleep(Duration::from_millis(5)) => break,
            else => break,
        }
    }
    println!("{n}");
    done.send(7).unwrap();
    println!("{}", stop.await.unwrap());
    drop(tx);

    // Two producers, a select! without `biased`: nothing lost or doubled.
    let (left, mut lefts) = mpsc::channel::<u32>(1);
    let (right, mut rights) = mpsc::unbounded_channel::<u32>();
    let sum = Arc::new(AtomicU32::new(0));
    let a = tokio::spawn(async move {
        for i in 0..500 {
            left.send(i).await.unwrap();
        }
    });
    let b = tokio::spawn(async move {
        for i in 0..500 {
            right.send(1000 + i).unwrap();
        }
    });
    let mut seen = 0;
    loop {
        tokio::select! {
            Some(v) = lefts.recv() => {
                sum.fetch_add(v, Ordering::SeqCst);
                seen += 1;
            }
            Some(v) = rights.recv() => {
                sum.fetch_add(v, Ordering::SeqCst);
                seen += 1;
            }
            else => break,
        }
    }
    a.await.unwrap();
    b.await.unwrap();
    println!("{seen} {}", sum.load(Ordering::SeqCst));

    // A closed channel answers `None` to a pattern that takes it, and a time wins over nothing.
    let (gone, mut nothing) = mpsc::channel::<u32>(1);
    let (kept, quiet) = oneshot::channel::<u32>();
    drop(gone);
    tokio::select! {
        v = nothing.recv() => println!("closed {}", v.is_none()),
        _ = sleep(Duration::from_secs(30)) => println!("late"),
    }
    tokio::select! {
        Some(v) = nothing.recv() => println!("got {v}"),
        _ = quiet => println!("said"),
        _ = sleep(Duration::from_millis(5)) => println!("quiet"),
    }
    drop(kept);

    // Waiting on a task's handle: under `timeout`, and as an arm.
    let mut slow = tokio::spawn(async move {
        sleep(Duration::from_millis(100)).await;
        5u32
    });
    let early = timeout(Duration::from_millis(5), &mut slow).await;
    println!("early {}", early.is_err());
    let mut ticks = 0;
    loop {
        tokio::select! {
            r = &mut slow => {
                println!("slow {}", r.unwrap());
                break;
            }
            _ = sleep(Duration::from_millis(30)) => ticks += 1,
        }
    }
    println!("{}", ticks > 0);
    let quick = tokio::spawn(async move { String::from("quick") });
    println!("{}", timeout(Duration::from_secs(30), quick).await.unwrap().unwrap());

    // An interval: its first tick at once, then one a period, alone and as an arm.
    let started = tokio::time::Instant::now();
    let mut ticker = tokio::time::interval(Duration::from_millis(20));
    ticker.tick().await;
    println!("{}", started.elapsed() < Duration::from_millis(15));
    let (tx, mut rx) = mpsc::channel::<u32>(1);
    let feeder = tokio::spawn(async move {
        sleep(Duration::from_millis(110)).await;
        tx.send(9).await.unwrap();
    });
    let mut ticked = 0;
    loop {
        tokio::select! {
            _ = ticker.tick() => ticked += 1,
            Some(v) = rx.recv() => {
                println!("got {v}");
                break;
            }
        }
    }
    feeder.await.unwrap();
    println!("{} {}", (3..=7).contains(&ticked), started.elapsed() >= Duration::from_millis(100));

    // A `Notify`: a permit stored for want of a waiter, one waiter woken, all woken.
    let bell = std::sync::Arc::new(tokio::sync::Notify::new());
    bell.notify_one();
    bell.notify_one();
    bell.notified().await;
    println!("stored");
    tokio::select! {
        _ = bell.notified() => println!("rung"),
        _ = sleep(Duration::from_millis(20)) => println!("silent"),
    }
    let heard = std::sync::Arc::new(tokio::sync::Semaphore::new(0));
    let mut waiters = Vec::new();
    for _ in 0..3 {
        let bell = bell.clone();
        let heard = heard.clone();
        waiters.push(tokio::spawn(async move {
            bell.notified().await;
            heard.add_permits(1);
            bell.notified().await;
            heard.add_permits(1);
        }));
    }
    sleep(Duration::from_millis(50)).await;
    bell.notify_one();
    sleep(Duration::from_millis(50)).await;
    println!("{}", heard.available_permits());
    bell.notify_waiters();
    sleep(Duration::from_millis(50)).await;
    println!("{}", heard.available_permits());
    bell.notify_waiters();
    for w in waiters {
        w.await.unwrap();
    }
    println!("{}", heard.available_permits());
}
