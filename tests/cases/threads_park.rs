//! `park` and `unpark`, and what a `JoinHandle` says of its thread.
use std::sync::Arc;
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

fn main() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let seen = log.clone();
    let sleeper = thread::Builder::new()
        .name("sleeper".to_string())
        .spawn(move || {
            thread::park();
            seen.lock().unwrap().push("woken");
        })
        .unwrap();
    thread::sleep(Duration::from_millis(10));
    log.lock().unwrap().push("waking");
    println!("{:?} finished {}", sleeper.thread().name(), sleeper.is_finished());
    sleeper.thread().unpark();
    sleeper.join().unwrap();
    let events = log.lock().unwrap().clone();
    println!("{events:?}");
    thread::current().unpark();
    thread::park();
    thread::park_timeout(Duration::from_millis(2));
    println!("{:?}", thread::current().name());
}
