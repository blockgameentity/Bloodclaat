use std::sync::{Arc, Mutex, MutexGuard, RwLock};

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

struct Tracked<T> { inner: RwLock<T>, count: u64 }
impl<T> Tracked<T> {
    fn new(v: T) -> Self { Tracked { inner: RwLock::new(v), count: 0 } }
    fn read(&self) -> std::sync::RwLockReadGuard<'_, T> { self.inner.read().unwrap() }
    fn write(&self) -> std::sync::RwLockWriteGuard<'_, T> { self.inner.write().unwrap() }
}

struct Port { tasks: Mutex<Vec<u32>>, done: Mutex<bool> }

pub fn run() -> String {
    let port = Arc::new(Port { tasks: Mutex::new(vec![1, 2]), done: Mutex::new(false) });
    lock(&port.tasks).push(3);
    *lock(&port.done) = true;
    let t: Tracked<Vec<u64>> = Tracked::new(Vec::new());
    t.write().push(7);
    let seen = t.read().len();
    format!("{} {} {seen} {}", lock(&port.tasks).len(), *lock(&port.done), t.count)
}
