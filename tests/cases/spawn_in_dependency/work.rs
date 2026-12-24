use std::sync::mpsc;
use std::thread;

pub fn summed(upto: u64) -> u64 {
    let worker = thread::spawn(move || (1..=upto).sum::<u64>());
    worker.join().unwrap()
}

pub fn sent(n: u64) -> u64 {
    let (tx, rx) = mpsc::channel();
    let worker = thread::spawn(move || {
        for i in 0..n {
            tx.send(i * i).unwrap();
        }
    });
    let total = rx.iter().sum();
    worker.join().unwrap();
    total
}
