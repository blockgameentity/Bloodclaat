//! An `Arc` given up for a raw pointer and taken back: the count, two owners and the order of drops.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

struct Queue {
    name: &'static str,
    total: Mutex<u32>,
    seen: AtomicU32,
}

impl Drop for Queue {
    fn drop(&mut self) {
        println!("drop {}", self.name);
    }
}

fn open(name: &'static str) -> *const Queue {
    Arc::into_raw(Arc::new(Queue { name, total: Mutex::new(0), seen: AtomicU32::new(0) }))
}

// A new owner of the queue behind `handle`.
fn queue(handle: *const Queue) -> Option<Arc<Queue>> {
    if handle.is_null() {
        return None;
    }
    unsafe {
        Arc::increment_strong_count(handle);
        Some(Arc::from_raw(handle))
    }
}

fn add(handle: *const Queue, n: u32) {
    if let Some(q) = queue(handle) {
        *q.total.lock().unwrap() += n;
        q.seen.fetch_add(1, Ordering::SeqCst);
        println!("{} {} {} owners {}", q.name, *q.total.lock().unwrap(), q.seen.load(Ordering::SeqCst), Arc::strong_count(&q));
    }
}

fn close(handle: *const Queue) {
    if !handle.is_null() {
        unsafe { Arc::decrement_strong_count(handle) };
    }
}

fn main() {
    let a = open("a");
    let b = open("b");
    let handles = [a, b, std::ptr::null()];
    for (i, h) in handles.iter().enumerate() {
        add(*h, i as u32 + 1);
    }
    println!("{} {} {}", a == b, a.is_null(), a as usize % 8);
    add(a, 10);

    let second = queue(a).unwrap();
    println!("{} {}", Arc::as_ptr(&second) == a, Arc::as_ptr(&second) as usize == a as usize);
    close(a);
    println!("closed a, owners {}", Arc::strong_count(&second));
    let raw = Arc::into_raw(second);
    println!("{}", raw == a);
    let back = unsafe { Arc::from_raw(raw) };
    println!("owners {}", Arc::strong_count(&back));
    drop(back);
    println!("closing b");
    close(b);
    let kept = Arc::new(Queue { name: "kept", total: Mutex::new(5), seen: AtomicU32::new(0) });
    std::mem::forget(kept.clone());
    println!("owners {}", Arc::strong_count(&kept));
    println!("end");
}
