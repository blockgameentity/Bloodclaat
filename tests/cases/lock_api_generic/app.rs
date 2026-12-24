//! Generic methods lock through `lock_api`, itself one of the crates: a slab for each type, and what
//! one holder writes under the lock the others read.
use lock_api::mutex::{Mutex, MutexGuard, RawSpin};
use std::sync::Arc;

struct Live<P> {
    state: Mutex<RawSpin, Vec<P>>,
}

impl<P: Clone> Live<P> {
    fn st(&self) -> MutexGuard<'_, RawSpin, Vec<P>> {
        self.state.lock()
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
    println!("{} {}", a.count(), b.count());
    let c: Live<u32> = Live { state: Mutex::new(Vec::new()) };
    c.push(9);
    println!("{}", c.count());
}
