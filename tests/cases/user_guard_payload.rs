use std::ops::{Deref, DerefMut};
use std::sync::{LazyLock, RwLock, RwLockReadGuard, RwLockWriteGuard};

struct Held<G>(Option<G>);
impl<G> Deref for Held<G> { type Target = G; fn deref(&self) -> &G { self.0.as_ref().expect("live guard") } }
impl<G> DerefMut for Held<G> { fn deref_mut(&mut self) -> &mut G { self.0.as_mut().expect("live guard") } }

struct Tracked<T> { inner: RwLock<T> }
impl<T> Tracked<T> {
    fn new(v: T) -> Self { Tracked { inner: RwLock::new(v) } }
    fn read(&self) -> Held<RwLockReadGuard<'_, T>> { Held(Some(self.inner.read().unwrap())) }
    fn write(&self) -> Held<RwLockWriteGuard<'_, T>> { Held(Some(self.inner.write().unwrap())) }
}

static IMPORTS: LazyLock<Tracked<Vec<u64>>> = LazyLock::new(|| Tracked::new(Vec::new()));

pub fn run() -> String {
    IMPORTS.write().push(4);
    IMPORTS.write().push(5);
    let n = IMPORTS.read().len();
    let g = IMPORTS.read();
    let first = g[0];
    drop(g);
    let mut w = IMPORTS.write();
    w.push(9);
    drop(w);
    format!("{n} {first} {}", IMPORTS.read().len())
}
