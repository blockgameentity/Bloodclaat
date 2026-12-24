use parking_lot::Mutex;

pub fn run() -> String {
    // No function is written for the `new` of the lock: the translator's own lock stands for it.
    let held = Mutex::new(base::made());
    let n = *held.lock();
    n.to_string()
}
