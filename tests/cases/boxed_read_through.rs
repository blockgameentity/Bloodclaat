//! A boxed struct read through its raw pointer: a lock and an atomic in it are the same ones for
//! every thread that reaches them.

use std::ffi::c_void;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

struct Counter {
    number: u64,
    total: Mutex<u64>,
    hits: AtomicU64,
}

unsafe fn add(context: *mut c_void, by: u64) {
    let counter = unsafe { &*(context as *const Counter) };
    *counter.total.lock().unwrap() += by + counter.number;
    counter.hits.fetch_add(1, Ordering::SeqCst);
}

pub fn run() -> String {
    let made = Box::into_raw(Box::new(Counter { number: 1, total: Mutex::new(0), hits: AtomicU64::new(0) })) as usize;
    let threads: Vec<_> = (0..4)
        .map(|t| {
            std::thread::spawn(move || {
                for _ in 0..500 {
                    unsafe { add(made as *mut c_void, t) };
                }
            })
        })
        .collect();
    for thread in threads {
        thread.join().unwrap();
    }
    let counter = unsafe { Box::from_raw(made as *mut Counter) };
    let total = *counter.total.lock().unwrap();
    format!("{total} {}", counter.hits.load(Ordering::SeqCst))
}
