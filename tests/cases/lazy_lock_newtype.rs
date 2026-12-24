// A `LazyLock` static of a newtype around a lock, whose contents have drop work: every use reaches
// the one registry, and nothing of it ends early.
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, MutexGuard};

struct Held(u32);

impl Drop for Held {
    fn drop(&mut self) {
        LOG.lock().unwrap().push(self.0);
    }
}

static LOG: LazyLock<Mutex<Vec<u32>>> = LazyLock::new(Default::default);

struct State {
    fd: Arc<Held>,
}

struct TileRegistry<T> {
    held: HashMap<u32, T>,
    seen: u32,
}

impl<T> Default for TileRegistry<T> {
    fn default() -> Self {
        TileRegistry { held: HashMap::new(), seen: 0 }
    }
}

type Registry = TileRegistry<Arc<State>>;

struct RegLock(Mutex<Registry>);

impl Default for RegLock {
    fn default() -> Self {
        Self(Mutex::new(Registry::default()))
    }
}

impl RegLock {
    fn lock(&self) -> MutexGuard<'_, Registry> {
        self.0.lock().unwrap()
    }
}

static REG: LazyLock<RegLock> = LazyLock::new(RegLock::default);

fn add(n: u32) {
    let state = Arc::new(State { fd: Arc::new(Held(n * 10)) });
    let mut reg = REG.lock();
    reg.held.insert(n, state);
    reg.seen += 1;
}

pub fn run() -> String {
    add(1);
    add(2);
    let before = LOG.lock().unwrap().len();
    REG.lock().held.remove(&1);
    let first = REG.lock().held.get(&2).map(|s| s.fd.0);
    let reg = REG.lock();
    let log = LOG.lock().unwrap().clone();
    format!("{before} {log:?} {first:?} {} {}", reg.held.len(), reg.seen)
}
