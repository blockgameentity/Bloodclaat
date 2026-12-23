//! `thread::scope`: threads that borrow what outlives them, joined by hand or by the scope.
use std::cell::Cell;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::thread;
use std::time::Duration;

thread_local! {
    static DEPTH: Cell<u64> = Cell::new(0);
}

fn twice(of: &[u64]) -> u64 {
    DEPTH.set(DEPTH.get() + 1);
    of.iter().sum::<u64>() * 2 + DEPTH.get()
}

fn main() {
    DEPTH.set(100);
    let numbers: Vec<u64> = (1..=100).collect();
    let next = AtomicU64::new(0);
    let taken = Mutex::new(Vec::new());
    thread::scope(|s| {
        for _ in 0..40 {
            s.spawn(|| {
                loop {
                    let at = next.fetch_add(1, Ordering::SeqCst) as usize;
                    if at >= numbers.len() {
                        break;
                    }
                    thread::sleep(Duration::from_micros(10));
                    taken.lock().unwrap().push(numbers[at]);
                }
            });
        }
    });
    let mut all = taken.lock().unwrap().clone();
    all.sort();
    println!("{}", all == numbers);

    let total = thread::scope(|s| {
        let first = s.spawn(|| twice(&numbers[..50]));
        let second = s.spawn(|| twice(&numbers[50..]));
        first.join().unwrap() + second.join().unwrap()
    });
    println!("{total} {}", DEPTH.get());

    for _ in 0..50 {
        let once: OnceLock<u64> = OnceLock::new();
        let made = AtomicU64::new(0);
        let make = |i: u64| {
            made.fetch_add(1, Ordering::SeqCst);
            thread::sleep(Duration::from_micros(100));
            i
        };
        thread::scope(|s| {
            let one = s.spawn(|| *once.get_or_init(|| make(1)));
            let two = s.spawn(|| *once.get_or_init(|| make(2)));
            let (one, two) = (one.join().unwrap(), two.join().unwrap());
            assert!(one == two && *once.get().unwrap() == one);
        });
        assert!(made.load(Ordering::SeqCst) == 1);
    }
    println!("made once");
}
