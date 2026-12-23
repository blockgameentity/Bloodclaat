//! A `Condvar` lets its lock go while it waits and has it again after, woken one or all at a time.
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::Duration;

static READY: Mutex<u64> = Mutex::new(0);
static CHANGED: Condvar = Condvar::new();

struct Queue {
    items: Mutex<Vec<u64>>,
    some: Condvar,
}

fn consume(q: &Queue) -> u64 {
    let mut sum = 0;
    loop {
        let mut items = q.items.lock().unwrap();
        while items.len() == 0 {
            items = q.some.wait(items).unwrap();
        }
        let item = items.pop().unwrap();
        if item == 0 {
            return sum;
        }
        sum += item;
    }
}

fn give(q: &Queue, item: u64) {
    q.items.lock().unwrap().insert(0, item);
    q.some.notify_one();
}

/// Waits a while for what never comes, and for what another thread soon brings.
fn patience() -> (bool, bool, u64) {
    let held = Mutex::new(3u64);
    let never = Condvar::new();
    let guard = held.lock().unwrap();
    let (guard, out) = never.wait_timeout(guard, Duration::from_millis(20)).unwrap();
    let alone = out.timed_out();
    let value = *guard;
    drop(guard);
    let both = Arc::new((Mutex::new(false), Condvar::new()));
    let other = Arc::clone(&both);
    let helper = thread::spawn(move || {
        *other.0.lock().unwrap() = true;
        other.1.notify_one();
    });
    let mut done = both.0.lock().unwrap();
    let mut late = false;
    while !*done {
        let (next, out) = both.1.wait_timeout(done, Duration::from_secs(60)).unwrap();
        done = next;
        late = late || out.timed_out();
    }
    drop(done);
    helper.join().unwrap();
    (alone, late, value)
}

fn arrive(i: u64) -> u64 {
    let mut ready = READY.lock().unwrap();
    *ready += 1;
    CHANGED.notify_all();
    while *ready < 40 {
        ready = CHANGED.wait(ready).unwrap();
    }
    i
}

fn main() {
    let q = Arc::new(Queue { items: Mutex::new(Vec::new()), some: Condvar::new() });
    let mut consumers = Vec::new();
    for _ in 0..24 {
        let q = Arc::clone(&q);
        consumers.push(thread::spawn(move || consume(&q)));
    }
    for i in 1..=2000u64 {
        give(&q, i);
    }
    for _ in 0..24 {
        give(&q, 0);
    }
    let sum: u64 = consumers.into_iter().map(|c| c.join().unwrap()).sum();
    let waiters: Vec<_> = (0..40u64).map(|i| thread::spawn(move || arrive(i))).collect();
    let arrived: u64 = waiters.into_iter().map(|w| w.join().unwrap()).sum();
    println!("{sum} {arrived} {}", *READY.lock().unwrap());
    println!("{:?}", patience());
}
