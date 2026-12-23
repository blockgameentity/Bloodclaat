// A `LazyLock` static of a generic struct with a lock and a count: every use reaches the same ones.
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{LazyLock, RwLock};

struct Tracked<T> {
    inner: RwLock<T>,
    generation: AtomicU64,
}

impl<T> Tracked<T> {
    fn add(&self) -> u64 {
        self.generation.fetch_add(1, Ordering::Relaxed) + 1
    }
}

static IMPORTS: LazyLock<Tracked<Vec<u32>>> =
    LazyLock::new(|| Tracked { inner: RwLock::new(vec![4, 5]), generation: AtomicU64::new(0) });

pub fn run() -> String {
    IMPORTS.add();
    let n = IMPORTS.add();
    let all = IMPORTS.inner.read().unwrap();
    format!("{n} {}", all[1])
}
