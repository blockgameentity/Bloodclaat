//! `tokio::time::timeout` of a receive: it gives the message, the close, or gives up.

use std::time::Duration;
use tokio::sync::{mpsc, oneshot};
use tokio::time::{sleep, timeout};

const LONG: Duration = Duration::from_secs(30);
const SHORT: Duration = Duration::from_millis(20);

#[tokio::main]
async fn main() {
    let (tx, mut rx) = mpsc::channel::<u32>(1);
    match timeout(SHORT, rx.recv()).await {
        Ok(got) => println!("got {got:?}"),
        Err(_) => println!("nothing yet"),
    }
    let sender = tokio::spawn(async move {
        for n in 0..3 {
            sleep(Duration::from_millis(3)).await;
            tx.send(n).await.unwrap();
        }
    });
    loop {
        match timeout(LONG, rx.recv()).await {
            Ok(Some(n)) => print!("{n} "),
            Ok(None) => break,
            Err(_) => println!("late"),
        }
    }
    println!();
    sender.await.unwrap();

    let (done, waiting) = oneshot::channel::<String>();
    let worker = tokio::spawn(async move {
        sleep(Duration::from_millis(5)).await;
        done.send(String::from("done")).unwrap();
    });
    match timeout(LONG, waiting).await {
        Ok(Ok(said)) => println!("{said}"),
        Ok(Err(_)) => println!("closed"),
        Err(_) => println!("late"),
    }
    worker.await.unwrap();

    let (kept, mut slow) = oneshot::channel::<u32>();
    println!("{}", timeout(SHORT, &mut slow).await.is_err());
    drop(kept);
    println!("{}", matches!(timeout(LONG, slow).await, Ok(Err(_))));
}
