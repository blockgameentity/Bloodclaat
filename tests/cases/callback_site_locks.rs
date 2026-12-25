//! A static that holds a lock beside its atomics is one value: `main` and a function C calls, on this thread and on one C
//! started, lock the same lock and add to the same atomics.
use std::ffi::c_void;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

struct Stats {
    hits: AtomicU32,
    seen: Mutex<Vec<u32>>,
}

static STATS: Stats = Stats { hits: AtomicU32::new(0), seen: Mutex::new(Vec::new()) };

unsafe extern "C" {
    fn pthread_create(thread: *mut u64, attr: *const c_void, start: extern "C" fn(*mut c_void) -> *mut c_void, arg: *mut c_void) -> i32;
    fn pthread_join(thread: u64, answer: *mut *mut c_void) -> i32;
}

fn note(n: u32) {
    STATS.hits.fetch_add(1, Ordering::SeqCst);
    STATS.seen.lock().unwrap().push(n);
}

extern "C" fn count(arg: *mut c_void) -> *mut c_void {
    for n in 0..100 {
        note(n);
    }
    arg
}

fn main() {
    note(1000);
    let mut thread = 0u64;
    assert_eq!(unsafe { pthread_create(&mut thread, std::ptr::null(), count, std::ptr::null_mut()) }, 0);
    assert_eq!(unsafe { pthread_join(thread, std::ptr::null_mut()) }, 0);
    count(std::ptr::null_mut());
    note(2000);
    let seen = STATS.seen.lock().unwrap();
    let mut all = 0u32;
    for n in seen.iter() {
        all += n;
    }
    println!("{} {} {all}", STATS.hits.load(Ordering::SeqCst), seen.len());
}
