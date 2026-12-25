//! A static struct whose atomic is lent out for good, so it is a cell, is one value for `main` and a function C calls on
//! a thread of its own.
use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

struct Stats {
    waits: AtomicU64,
    hits: AtomicU32,
}

static STATS: Stats = Stats { waits: AtomicU64::new(0), hits: AtomicU32::new(0) };

unsafe extern "C" {
    fn pthread_create(thread: *mut u64, attr: *const c_void, start: extern "C" fn(*mut c_void) -> *mut c_void, arg: *mut c_void) -> i32;
    fn pthread_join(thread: u64, answer: *mut *mut c_void) -> i32;
}

fn add(to: &'static AtomicU64) {
    to.fetch_add(1, Ordering::SeqCst);
}

extern "C" fn count(arg: *mut c_void) -> *mut c_void {
    for _ in 0..1000 {
        add(&STATS.waits);
        STATS.hits.fetch_add(2, Ordering::SeqCst);
    }
    arg
}

fn main() {
    add(&STATS.waits);
    let mut thread = 0u64;
    assert_eq!(unsafe { pthread_create(&mut thread, std::ptr::null(), count, std::ptr::null_mut()) }, 0);
    assert_eq!(unsafe { pthread_join(thread, std::ptr::null_mut()) }, 0);
    count(std::ptr::null_mut());
    println!("{} {}", STATS.waits.load(Ordering::SeqCst), STATS.hits.load(Ordering::SeqCst));
}
