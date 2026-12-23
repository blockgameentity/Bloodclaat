//! `Condvar::wait_while` waits for as long as its closure says so of the guarded value.
use std::sync::{Arc, Condvar, Mutex};
use std::thread;

struct Gate {
    open: Mutex<u64>,
    moved: Condvar,
}

fn pass(g: &Gate) -> u64 {
    let mut at = g.moved.wait_while(g.open.lock().unwrap(), |n| *n < 8).unwrap();
    *at += 1;
    g.moved.notify_all();
    *at
}

fn main() {
    let g = Arc::new(Gate { open: Mutex::new(0), moved: Condvar::new() });
    let passers: Vec<_> = (0..8).map(|_| { let g = Arc::clone(&g); thread::spawn(move || pass(&g)) }).collect();
    for _ in 0..8 {
        *g.open.lock().unwrap() += 1;
        g.moved.notify_all();
    }
    let sum: u64 = passers.into_iter().map(|p| p.join().unwrap()).sum();
    let last = g.moved.wait_while(g.open.lock().unwrap(), |n| *n < 16).unwrap();
    println!("{sum} {}", *last);
    drop(last);
    println!("{:?}", counted());
}

/// The closure may change what it looks at.
fn counted() -> u64 {
    let g = Gate { open: Mutex::new(0), moved: Condvar::new() };
    let held = g.moved.wait_while(g.open.lock().unwrap(), |n| {
        *n += 5;
        false
    }).unwrap();
    let n = *held;
    drop(held);
    n
}
