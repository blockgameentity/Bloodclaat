//@ gaps-in: spin fastrand
//! The channels of flume: a bound that fills, a receiver that waits, more than one receiver, both ends gone, and when the
//! messages nobody took end: with the last end of all, not with the last receiver.
use std::time::Duration;

struct Loud(u32);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn blocking() {
    let (tx, rx) = flume::unbounded();
    let sender = std::thread::spawn(move || {
        for n in 0..5 {
            tx.send(n).unwrap();
        }
    });
    let mut sum = 0;
    while let Ok(n) = rx.recv() {
        sum += n;
    }
    sender.join().unwrap();
    println!("sum {sum}, then {:?} {:?}", rx.recv(), rx.try_recv());
    let (tx, rx) = flume::bounded(1);
    println!("{:?} {:?} {}", tx.try_send(1), tx.try_send(2), tx.is_full());
    drop(rx);
    println!("{:?} {}", tx.send(3), tx.is_disconnected());
}

#[tokio::main]
async fn main() {
    blocking();

    let (tx, rx) = flume::unbounded::<String>();
    let waiting = tokio::spawn(async move {
        let mut got = vec![];
        while let Ok(text) = rx.recv_async().await {
            got.push(text);
        }
        got
    });
    for word in ["one", "two", "three"] {
        tokio::time::sleep(Duration::from_millis(10)).await;
        tx.send_async(word.to_string()).await.unwrap();
    }
    drop(tx);
    println!("{:?}", waiting.await.unwrap());

    // The second one waits for room.
    let (tx, rx) = flume::bounded::<u32>(1);
    let other = tx.clone();
    let filling = tokio::spawn(async move {
        for n in 0..4 {
            other.send_async(n).await.unwrap();
        }
    });
    tokio::time::sleep(Duration::from_millis(20)).await;
    println!("{} waiting to be taken, of {} senders", rx.len(), rx.sender_count());
    for _ in 0..4 {
        println!("{:?}", rx.recv_async().await);
    }
    filling.await.unwrap();
    println!("{:?} {:?}", rx.recv_timeout(Duration::from_millis(20)), tx.capacity());

    let (tx, rx) = flume::unbounded();
    tx.send(Loud(1)).unwrap();
    tx.send(Loud(2)).unwrap();
    let first = rx.recv_async().await.unwrap();
    println!("first {}", first.0);
    drop(first);
    drop(rx);
    println!("the receiver is gone, {} left", tx.len());
    let back = tx.send_async(Loud(3)).await;
    println!("sent {}", back.is_err());
    drop(back);
    drop(tx);
    println!("both are gone");

    // Two receivers share what is sent; each message goes to one of them.
    let (tx, rx) = flume::bounded::<u32>(4);
    let takers: Vec<_> = (0..2)
        .map(|_| {
            let rx = rx.clone();
            std::thread::spawn(move || rx.iter().sum::<u32>())
        })
        .collect();
    drop(rx);
    for n in 0..1000 {
        tx.send(n).unwrap();
    }
    println!("{} receive, same channel {}", tx.receiver_count(), tx.same_channel(&tx.clone()));
    drop(tx);
    println!("{}", takers.into_iter().map(|t| t.join().unwrap()).sum::<u32>());
}
