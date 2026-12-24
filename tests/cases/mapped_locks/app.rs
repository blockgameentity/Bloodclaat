//! `parking_lot`'s locks by its own names, in fields, parameters and answers.
use parking_lot::{Mutex, MutexGuard, RwLock, RwLockReadGuard, RwLockWriteGuard};
use std::sync::Arc;

struct State {
    log: Mutex<Vec<u32>>,
    total: RwLock<u64>,
}

fn held(s: &State) -> MutexGuard<'_, Vec<u32>> {
    s.log.lock()
}

fn peek(s: &State) -> RwLockReadGuard<'_, u64> {
    s.total.read()
}

fn change(s: &State) -> RwLockWriteGuard<'_, u64> {
    s.total.write()
}

fn record(s: &State, n: u32) {
    held(s).push(n);
    *change(s) += u64::from(n);
}

fn main() {
    let a = Arc::new(State { log: Mutex::new(Vec::new()), total: RwLock::new(0) });
    let b = Arc::clone(&a);
    record(&a, 3);
    record(&b, 4);
    let log = held(&a);
    println!("{} {} {}", log.len(), log[0], log[1]);
    drop(log);
    println!("{}", *peek(&b));
}
