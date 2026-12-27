//! `mpsc`: what is received, in what order, and what each side says when the other is gone.
use std::sync::mpsc::{self, RecvTimeoutError, TryRecvError};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

struct Loud(u64);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("dropped {}", self.0);
    }
}

fn main() {
    let (tx, rx) = mpsc::channel::<String>();
    let producers: Vec<_> = (0..4)
        .map(|i| {
            let tx = tx.clone();
            thread::spawn(move || {
                for j in 0..5 {
                    tx.send(format!("{i}{j}")).unwrap();
                }
            })
        })
        .collect();
    drop(tx);
    let mut got = Vec::new();
    while let Ok(line) = rx.recv() {
        got.push(line);
    }
    for producer in producers {
        producer.join().unwrap();
    }
    got.sort();
    println!("{got:?}");
    println!("{:?}", rx.recv());
    println!("{}", rx.try_recv() == Err(TryRecvError::Disconnected));

    let (tx, rx) = mpsc::channel::<u64>();
    println!("{:?}", rx.try_recv());
    println!("{:?}", rx.recv_timeout(Duration::from_millis(2)));
    tx.send(7).unwrap();
    println!("{:?}", rx.recv_timeout(Duration::from_millis(2)));
    drop(rx);
    println!("{}", tx.send(8).is_err());

    for bound in [0, 1, 3u64] {
        let (tx, rx) = mpsc::sync_channel::<u64>(bound as usize);
        let done = Arc::new(Mutex::new(0u64));
        let sent = done.clone();
        let sender = thread::spawn(move || {
            for i in 0..6 {
                tx.send(i).unwrap();
                *sent.lock().unwrap() = i + 1;
            }
        });
        // On a busy machine the sender may start late.
        while *done.lock().unwrap() < bound {
            thread::sleep(Duration::from_millis(1));
        }
        thread::sleep(Duration::from_millis(20));
        println!("bound {bound}: {} sent before a receive", *done.lock().unwrap());
        let mut all = Vec::new();
        while let Ok(i) = rx.recv() {
            all.push(i);
        }
        sender.join().unwrap();
        println!("{all:?} {}", *done.lock().unwrap());
    }

    let (tx, rx) = mpsc::channel::<Loud>();
    thread::spawn(move || {
        tx.send(Loud(1)).unwrap();
        tx.send(Loud(2)).unwrap();
    })
    .join()
    .unwrap();
    let first = rx.recv().unwrap();
    println!("received {}", first.0);
    drop(rx);
    println!("receiver gone");
}
