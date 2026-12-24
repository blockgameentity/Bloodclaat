//! A local that only a closure within a closure gives away, under its own name or another.
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

fn step(done: &AtomicUsize) -> usize {
    done.fetch_add(1, Ordering::Relaxed)
}

fn stopped(flag: &AtomicBool) -> bool {
    flag.load(Ordering::Acquire)
}

fn batch(n: usize) -> usize {
    let (done, hit) = (AtomicUsize::new(0), AtomicBool::new(false));
    std::thread::scope(|s| {
        let hit = &hit;
        let done = &done;
        for _ in 0..4 {
            s.spawn(move || {
                while !stopped(hit) {
                    if step(done) >= n {
                        hit.store(true, Ordering::Release);
                    }
                }
            });
        }
    });
    done.load(Ordering::Relaxed) - done.load(Ordering::Relaxed) + n
}

pub fn run() -> String {
    format!("{}\n", batch(1000))
}
