//! A lazy static of a struct that holds a function pointer beside a lock, as a table that calls
//! back after each release does: the pointer is called through the static from any thread.
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{LazyLock, RwLock};

struct Tracked<T> {
    inner: RwLock<T>,
    after_release: fn(),
    generation: AtomicU64,
}

impl<T> Tracked<T> {
    fn new(v: T, after_release: fn()) -> Self {
        Tracked { inner: RwLock::new(v), after_release, generation: AtomicU64::new(0) }
    }

    fn change(&self, f: impl FnOnce(&mut T)) {
        self.generation.fetch_add(1, Relaxed);
        let mut held = self.inner.write().unwrap();
        f(&mut held);
        drop(held);
        (self.after_release)();
    }
}

static RELEASED: AtomicU64 = AtomicU64::new(0);

fn retract() {
    RELEASED.fetch_add(1, Relaxed);
}

static IMPORTS: LazyLock<Tracked<Vec<u64>>> = LazyLock::new(|| Tracked::new(Vec::new(), retract));

fn main() {
    IMPORTS.change(|v| v.push(1));
    std::thread::spawn(|| IMPORTS.change(|v| v.push(2))).join().unwrap();
    println!("{:?}", *IMPORTS.inner.read().unwrap());
    println!("{} {}", IMPORTS.generation.load(Relaxed), RELEASED.load(Relaxed));
}
