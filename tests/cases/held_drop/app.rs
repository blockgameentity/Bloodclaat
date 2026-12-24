//! A `Drop` that ends what it holds: a generic wrapper's guard of a lock, which the lock is free of
//! from then on, a plain struct's, and a value with a `Drop` of its own, in the order Rust ends them.
use parking_lot::{Mutex, MutexGuard, RwLock, RwLockReadGuard, RwLockWriteGuard};
use std::sync::LazyLock;

struct Held<G>(Option<G>, u32);

impl<G> Drop for Held<G> {
    fn drop(&mut self) {
        println!("held {} going", self.1);
        drop(self.0.take());
        println!("held {} gone", self.1);
    }
}

struct Plain<'a> {
    guard: Option<MutexGuard<'a, u32>>,
    loud: Option<Loud>,
}

impl Drop for Plain<'_> {
    fn drop(&mut self) {
        println!("plain going");
        drop(self.guard.take());
        drop(self.loud.take());
        println!("plain gone");
    }
}

struct Cleared<'a>(Option<MutexGuard<'a, u32>>);

impl Drop for Cleared<'_> {
    fn drop(&mut self) {
        self.0 = None;
    }
}

struct Loud(u32);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("loud {}", self.0);
    }
}

static ONE: LazyLock<Mutex<u32>> = LazyLock::new(|| Mutex::new(1));
static MANY: LazyLock<RwLock<u32>> = LazyLock::new(|| RwLock::new(2));

fn free(at: &str) {
    let one = ONE.try_lock().is_some();
    let read = MANY.try_read().is_some();
    let write = MANY.try_write().is_some();
    println!("{at}: {one} {read} {write}");
}

fn mutex() -> u32 {
    let held = Held(Some(ONE.lock()), 1);
    free("mutex held");
    **held.0.as_ref().unwrap()
}

fn read() -> u32 {
    let held: Held<RwLockReadGuard<u32>> = Held(Some(MANY.read()), 2);
    free("read held");
    **held.0.as_ref().unwrap()
}

fn write() -> u32 {
    let held: Held<RwLockWriteGuard<u32>> = Held(Some(MANY.write()), 3);
    free("write held");
    **held.0.as_ref().unwrap()
}

fn other() {
    let _held = Held(Some(Loud(4)), 4);
    let _empty: Held<Loud> = Held(None, 5);
    let _number = Held(Some(6u32), 6);
}

fn plain() {
    let _plain = Plain { guard: Some(ONE.lock()), loud: Some(Loud(7)) };
    free("plain held");
}

fn cleared() {
    let _cleared = Cleared(Some(ONE.lock()));
    free("cleared held");
}

pub fn run() -> String {
    let a = mutex();
    free("after mutex");
    let b = read();
    free("after read");
    let c = write();
    free("after write");
    other();
    plain();
    free("after plain");
    cleared();
    free("after cleared");
    format!("{a} {b} {c}")
}
