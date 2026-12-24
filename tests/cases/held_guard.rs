//! A lock's guard inside a wrapper of the program's own, read through the wrapper's `Deref`.
use std::ops::Deref;
use std::sync::{RwLock, RwLockReadGuard};

pub struct Held<G>(Option<G>);

impl<G: Deref> Deref for Held<G> {
    type Target = G::Target;
    fn deref(&self) -> &G::Target {
        self.0.as_ref().expect("held")
    }
}

struct Tracked<T> {
    inner: RwLock<T>,
}

impl<T> Tracked<T> {
    fn read(&self) -> Held<RwLockReadGuard<'_, T>> {
        Held(Some(self.inner.read().unwrap()))
    }
}

static TABLE: std::sync::LazyLock<Tracked<Vec<u32>>> =
    std::sync::LazyLock::new(|| Tracked { inner: RwLock::new(vec![1, 2, 3]) });

fn total(all: &Vec<u32>) -> u32 {
    all.iter().sum()
}

fn read() -> String {
    let all = TABLE.read();
    let sum: u32 = all.iter().sum();
    let also = TABLE.read();
    format!("{} {} {}", sum, all.len(), total(&also))
}

pub fn run() -> String {
    let first = read();
    // Both guards are gone, so the lock is free to be written.
    TABLE.inner.write().unwrap().push(4);
    format!("{} then {}", first, read())
}
