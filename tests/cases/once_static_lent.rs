//! A `OnceLock` static of what holds atomics: lent where it is used, never copied.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

struct Trap {
    faults: AtomicU64,
    stage: AtomicU32,
    base: u64,
}

impl Trap {
    fn fault(&self, at: u64) -> bool {
        self.faults.fetch_add(1, Ordering::SeqCst);
        at >= self.base
    }

    fn count(&self) -> u64 {
        self.faults.load(Ordering::SeqCst)
    }

    // Holds its lend while the other thread makes one of its own.
    fn meet(&self) {
        self.stage.store(1, Ordering::SeqCst);
        while self.stage.load(Ordering::SeqCst) != 2 {
            std::thread::yield_now();
        }
    }

    fn answer(&self) {
        while self.stage.load(Ordering::SeqCst) != 1 {
            std::thread::yield_now();
        }
        self.stage.store(2, Ordering::SeqCst);
    }
}

static TRAP: OnceLock<Trap> = OnceLock::new();

fn fault(at: u64) -> bool {
    let Some(trap) = TRAP.get() else { return true };
    trap.fault(at)
}

fn main() {
    println!("{} {}", fault(5), TRAP.get().is_some());
    let made = Trap { faults: AtomicU64::new(0), stage: AtomicU32::new(0), base: 100 };
    println!("{}", TRAP.set(made).is_ok());
    println!("{} {} {}", fault(5), fault(200), TRAP.get().map_or(0, |t| t.count()));
    let other = std::thread::spawn(|| {
        if let Some(t) = TRAP.get() {
            t.answer();
        }
    });
    if let Some(t) = TRAP.get() {
        t.meet();
        println!("met {}", t.count());
    }
    other.join().unwrap();
    println!("{}", TRAP.get().expect("set").count());
}
