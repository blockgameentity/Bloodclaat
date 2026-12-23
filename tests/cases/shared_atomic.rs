//! An atomic inside a value behind `Arc<Mutex>` is changed where the value is held, never in a copy.
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
struct S { hits: AtomicU32, list: Vec<u32> }
pub fn run() -> String {
    let a = Arc::new(Mutex::new(S { hits: AtomicU32::new(1), list: vec![] }));
    let b = Arc::clone(&a);
    { let g = a.lock().unwrap(); g.hits.fetch_add(4, Ordering::SeqCst); }
    b.lock().unwrap().list.push(3);
    let g = b.lock().unwrap();
    format!("{} {:?} {}\n", g.hits.load(Ordering::SeqCst), g.list, Arc::strong_count(&a))
}
