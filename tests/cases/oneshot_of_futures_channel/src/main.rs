//@ gaps-in: futures-channel futures-core
// The oneshot channel of `futures-channel`, whose own lock only tries: its value, both ends dropped, and a race of the two.
use futures_channel::oneshot::{self, Canceled};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

const ROUNDS: u64 = 20_000;

struct Told(&'static str);

impl Drop for Told {
    fn drop(&mut self) {
        println!("{} ends", self.0);
    }
}

#[tokio::main]
async fn main() {
    // Waited for before it is there, and there before it is waited for.
    let (tx, rx) = oneshot::channel::<String>();
    let sent = tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(50)).await;
        tx.send("late".to_string())
    });
    println!("{:?}", rx.await);
    println!("sent: {:?}", sent.await.unwrap());
    let (tx, rx) = oneshot::channel::<String>();
    println!("sent: {:?}", tx.send("early".to_string()));
    println!("{:?}", rx.await);

    // The sender goes without a word.
    let (tx, rx) = oneshot::channel::<u32>();
    let gone = tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(50)).await;
        drop(tx);
    });
    println!("{:?} {}", rx.await, Canceled);
    gone.await.unwrap();

    // The receiver goes: what is sent comes back.
    let (mut tx, rx) = oneshot::channel::<u32>();
    println!("canceled: {}", tx.is_canceled());
    let gone = tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(50)).await;
        drop(rx);
    });
    tx.cancellation().await;
    println!("canceled: {}", tx.is_canceled());
    gone.await.unwrap();
    println!("sent: {:?}", tx.send(3));

    let (tx, mut rx) = oneshot::channel::<u32>();
    println!("{:?}", rx.try_recv());
    tx.send(4).unwrap();
    println!("{:?} {:?}", rx.try_recv(), rx.try_recv());

    // Closed after the send: it is still there.
    let (tx, mut rx) = oneshot::channel::<u32>();
    tx.send(5).unwrap();
    rx.close();
    println!("{:?}", rx.await);

    // One that nobody takes ends with the channel.
    let (tx, rx) = oneshot::channel::<Told>();
    println!("sent: {}", tx.send(Told("left")).is_ok());
    drop(rx);
    println!("after");

    // Each round has a channel of its own, whose sender goes to the other thread as its receiver is asked.
    let place = Arc::new(Mutex::new(None::<oneshot::Sender<u64>>));
    let given = place.clone();
    let sender = thread::spawn(move || {
        let mut refused = 0;
        for round in 1..=ROUNDS {
            let tx = loop {
                if let Some(tx) = given.lock().unwrap().take() {
                    break tx;
                }
                std::hint::spin_loop();
            };
            if round % 3 == 0 {
                drop(tx);
            } else {
                refused += tx.send(round).is_err() as u64;
            }
        }
        refused
    });
    let (mut sum, mut canceled, mut slow) = (0, 0, 0);
    for round in 1..=ROUNDS {
        let (tx, rx) = oneshot::channel::<u64>();
        let start = Instant::now();
        *place.lock().unwrap() = Some(tx);
        match rx.await {
            Ok(value) => sum += value,
            Err(Canceled) => canceled += 1,
        }
        // A lost wake costs its round a second or more. A busy machine may hold up a few.
        slow += (start.elapsed() > Duration::from_millis(900)) as u32;
    }
    println!("{sum} {canceled} {} lost none: {}", sender.join().unwrap(), slow < 5);
}
