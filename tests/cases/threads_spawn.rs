//! Spawned threads: what join answers, names and ids, and many more waiting than there are cores.
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

static RELEASE: AtomicU64 = AtomicU64::new(0);

fn waiter(i: u64) -> u64 {
    while RELEASE.load(Ordering::SeqCst) == 0 {
        thread::sleep(Duration::from_millis(1));
    }
    i * 3
}

fn named() {
    println!("in {}", thread::current().name().unwrap_or("?"));
}

fn main() {
    let text = String::from("moved in");
    let handle = thread::spawn(move || format!("{text} and back"));
    println!("{}", handle.join().unwrap());

    let shared = Arc::new(Mutex::new(0u64));
    let held = Arc::clone(&shared);
    let adder = thread::spawn(move || {
        *held.lock().unwrap() += 5;
    });
    adder.join().unwrap();
    println!("{} held by {}", *shared.lock().unwrap(), Arc::strong_count(&shared));

    let worker = thread::Builder::new().name("worker".into()).spawn(named).unwrap();
    worker.join().unwrap();

    let mine = thread::current().id();
    let other = thread::spawn(|| thread::current().id()).join().unwrap();
    println!("same thread: {}", mine == other);

    let waiters: Vec<_> = (0..40u64).map(|i| thread::spawn(move || waiter(i))).collect();
    thread::spawn(|| RELEASE.store(1, Ordering::SeqCst)).join().unwrap();
    let total: u64 = waiters.into_iter().map(|h| h.join().unwrap()).sum();
    println!("total {total}");

    thread::spawn(|| {
        while RELEASE.load(Ordering::SeqCst) != 2 {
            thread::sleep(Duration::from_millis(5));
        }
    });
    println!("leaving");
}
