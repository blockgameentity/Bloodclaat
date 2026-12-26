use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

// A constant inside a function whose type has the name of another struct of the crate, which holds an atomic and lies
// in a lock: only the constant's own is laid out by its initialiser.
mod plain;

struct Slot {
    uses: AtomicU32,
    size: u32,
}

struct Pool {
    slots: Mutex<Vec<Arc<Slot>>>,
    last: Mutex<Slot>,
}

impl Pool {
    fn total(&self) -> u32 {
        self.slots.lock().unwrap().iter().map(|s| s.uses.load(Ordering::Relaxed) * s.size).sum()
    }

    fn touch(&self, at: usize) -> u32 {
        let slot = self.slots.lock().unwrap()[at].clone();
        slot.uses.fetch_add(1, Ordering::Relaxed);
        let last = self.last.lock().unwrap();
        last.uses.fetch_add(slot.size, Ordering::Relaxed);
        last.uses.load(Ordering::Relaxed)
    }
}

fn main() {
    let slot = |size| Slot { uses: AtomicU32::new(0), size };
    let pool = Pool { slots: Mutex::new(vec![Arc::new(slot(2)), Arc::new(slot(5))]), last: Mutex::new(slot(0)) };
    println!("{} {} {}", pool.touch(0), pool.touch(1), pool.touch(1));
    println!("{} {}", pool.total(), plain::sum(3));
}
