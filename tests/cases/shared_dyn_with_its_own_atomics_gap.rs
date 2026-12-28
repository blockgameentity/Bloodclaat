//@ gap: reading a shared cell that holds a Cell or an atomic
// The atomics lie in the shared value itself: a copy read through the `Arc` would count for itself.
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

trait Hook {
    fn after(&self) -> u32;
}

struct Kept<T> {
    value: T,
}

struct Reward {
    counts: Kept<[AtomicU32; 2]>,
}

impl Hook for Reward {
    fn after(&self) -> u32 {
        self.counts.value[0].fetch_add(1, Ordering::Relaxed) + self.counts.value[1].fetch_add(2, Ordering::Relaxed)
    }
}

struct Quiet(String);

impl Drop for Quiet {
    fn drop(&mut self) {
        println!("{} dropped", self.0);
    }
}

impl Hook for Quiet {
    fn after(&self) -> u32 {
        0
    }
}

fn main() {
    let hooks: Vec<Arc<dyn Hook>> = vec![
        Arc::new(Reward { counts: Kept { value: [AtomicU32::new(1), AtomicU32::new(3)] } }),
        Arc::new(Quiet("quiet".to_string())),
        Arc::new(Reward { counts: Kept { value: [AtomicU32::new(1), AtomicU32::new(5)] } }),
    ];
    let again = hooks.clone();
    for h in hooks.iter().chain(again.iter()) {
        println!("{}", h.after());
    }
}
