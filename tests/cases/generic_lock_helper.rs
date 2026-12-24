//! A generic helper takes any lock, and generic methods reach their state through it: what one
//! holder writes under the lock the others read.
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex, MutexGuard};

struct Stat {
    name: &'static str,
    taken: AtomicU64,
}

static STAT: Stat = Stat { name: "queue", taken: AtomicU64::new(0) };

impl Stat {
    fn lock<'a, T>(&'static self, m: &'a Mutex<T>) -> MutexGuard<'a, T> {
        self.taken.fetch_add(1, Relaxed);
        m.lock().unwrap()
    }
}

struct Live<P> {
    state: Mutex<Vec<P>>,
}

impl<P: Clone> Live<P> {
    fn st(&self) -> MutexGuard<'_, Vec<P>> {
        STAT.lock(&self.state)
    }

    fn push(&self, p: P) {
        self.st().push(p);
    }

    fn count(&self) -> usize {
        self.st().len()
    }
}

fn main() {
    let a: Arc<Live<u64>> = Arc::new(Live { state: Mutex::new(Vec::new()) });
    let b = a.clone();
    a.push(1);
    b.push(2);
    println!("{} {} {}", a.count(), b.count(), STAT.name);
    println!("{}", STAT.taken.load(Relaxed));
}
