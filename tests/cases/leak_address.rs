// The address of a leaked value is one, whoever holds the reference.
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::Mutex;
struct Rec { id: usize, n: AtomicU32 }
static ALL: Mutex<Vec<&'static Rec>> = Mutex::new(Vec::new());
fn make(id: usize) -> &'static Rec {
    let r: &'static Rec = Box::leak(Box::new(Rec { id, n: AtomicU32::new(0) }));
    ALL.lock().unwrap().push(r);
    r
}
pub fn run() -> String {
    let a = make(1);
    let c = make(1);
    let b = ALL.lock().unwrap()[0];
    b.n.store(3, Relaxed);
    let s = format!("{} {}", std::ptr::eq(a, b), std::ptr::eq(a, c));
    format!("{s} {} {}", a.n.load(Relaxed), c.n.load(Relaxed))
}
