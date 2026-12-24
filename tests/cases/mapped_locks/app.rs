//! `parking_lot`'s locks by its own names, in fields, parameters and answers.
use parking_lot::{Mutex, MutexGuard, RwLock, RwLockReadGuard, RwLockWriteGuard};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

struct State {
    log: Mutex<Vec<u32>>,
    total: RwLock<u64>,
}

fn held(s: &State) -> MutexGuard<'_, Vec<u32>> {
    s.log.lock()
}

fn peek(s: &State) -> RwLockReadGuard<'_, u64> {
    s.total.read()
}

fn change(s: &State) -> RwLockWriteGuard<'_, u64> {
    s.total.write()
}

fn record(s: &State, n: u32) {
    held(s).push(n);
    *change(s) += u64::from(n);
}

/// What is held is not taken again, whether asked once or for a while.
fn tries(s: &State) {
    let held = s.log.lock();
    println!("{} {}", s.log.try_lock().is_some(), s.log.try_lock_for(Duration::from_millis(30)).is_none());
    let started = Instant::now();
    assert!(s.log.try_lock_for(Duration::from_millis(30)).is_none());
    println!("waited {}", started.elapsed() >= Duration::from_millis(30));
    drop(held);
    println!("{}", s.log.try_lock().is_some());
    if let Some(mut log) = s.log.try_lock() {
        log.push(5);
        println!("{} {}", log.len(), s.log.try_lock().is_none());
    }
    println!("{:?} {}", first(s), s.log.try_lock().is_some());

    let reading = s.total.try_read();
    println!("{} {} {}", reading.is_some(), s.total.try_read().is_some(), s.total.try_write().is_none());
    println!("{}", s.total.try_write_for(Duration::from_millis(10)).is_none());
    drop(reading);
    match s.total.try_write() {
        Some(mut total) => {
            *total += 100;
            println!("{}", s.total.try_read().is_none());
        }
        None => println!("still held"),
    }
    println!("{}", *s.total.read());
}

fn first(s: &State) -> Option<u32> {
    let log = s.log.try_lock()?;
    log.first().copied()
}

/// A wait that another thread ends in time.
fn handed_over() {
    let gate = Arc::new(Mutex::new(0u32));
    let taken = Arc::new(AtomicBool::new(false));
    let (there, told) = (Arc::clone(&gate), Arc::clone(&taken));
    let other = std::thread::spawn(move || {
        let mut held = there.lock();
        told.store(true, Ordering::SeqCst);
        std::thread::sleep(Duration::from_millis(30));
        *held = 7;
    });
    while !taken.load(Ordering::SeqCst) {
        std::thread::yield_now();
    }
    match gate.try_lock_for(Duration::from_secs(20)) {
        Some(held) => println!("got {}", *held),
        None => println!("timed out"),
    }
    other.join().unwrap();
}

fn owned() {
    let one = Mutex::new(vec![1u32, 2]);
    one.lock().push(3);
    println!("{:?}", one.into_inner());
    let many: Vec<Mutex<u32>> = (0..4).map(|n| Mutex::new(n)).collect();
    *many[2].lock() += 10;
    let out: Vec<u32> = many.into_iter().map(Mutex::into_inner).collect();
    println!("{out:?}");
}

fn main() {
    handed_over();
    owned();
    println!("{}", raw::version());
    tries(&State { log: Mutex::new(vec![9]), total: RwLock::new(1) });
    let a = Arc::new(State { log: Mutex::new(Vec::new()), total: RwLock::new(0) });
    let b = Arc::clone(&a);
    record(&a, 3);
    record(&b, 4);
    let log = held(&a);
    println!("{} {} {}", log.len(), log[0], log[1]);
    drop(log);
    println!("{}", *peek(&b));
}
