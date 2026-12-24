// A `fn main` that is not the program's: a module has one of its own, and it reaches a static whose
// reference is kept, which needs a service of the program.
use std::sync::atomic::{AtomicU64, Ordering};

mod tool {
    use std::sync::atomic::{AtomicU64, Ordering};

    pub struct Stats {
        pub runs: AtomicU64,
    }

    static STATS: Stats = Stats { runs: AtomicU64::new(0) };

    pub fn stats() -> &'static Stats {
        &STATS
    }

    pub fn main() -> u64 {
        stats().runs.fetch_add(1, Ordering::Relaxed) + 1
    }
}

struct Tool;

impl Tool {
    fn main(n: u64) -> u64 {
        tool::stats().runs.fetch_add(n, Ordering::Relaxed)
    }
}

static DONE: AtomicU64 = AtomicU64::new(0);

fn main() {
    println!("{}", tool::main());
    println!("{}", tool::main());
    println!("{}", Tool::main(10));
    DONE.fetch_add(tool::stats().runs.load(Ordering::Relaxed), Ordering::Relaxed);
    println!("{}", DONE.load(Ordering::Relaxed));
}
