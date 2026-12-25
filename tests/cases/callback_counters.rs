//! Statics of atomics, an array and a struct, that `main` and functions C calls both add to is one value: from C on the
//! thread that called it, from a thread C started, and from `main` afterwards. Each is one value.
use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, Ordering};

static CALLS: [AtomicU32; 2] = [const { AtomicU32::new(0) }; 2];

struct Seen {
    hits: AtomicU32,
    name: &'static str,
}

static SEEN: Seen = Seen { hits: AtomicU32::new(0), name: "seen" };

unsafe extern "C" {
    fn qsort(base: *mut u32, n: usize, size: usize, by: unsafe extern "C" fn(*const u32, *const u32) -> i32);
    fn pthread_create(thread: *mut u64, attr: *const c_void, start: extern "C" fn(*mut c_void) -> *mut c_void, arg: *mut c_void) -> i32;
    fn pthread_join(thread: u64, answer: *mut *mut c_void) -> i32;
}

unsafe extern "C" fn by(a: *const u32, b: *const u32) -> i32 {
    CALLS[0].fetch_add(1, Ordering::SeqCst);
    SEEN.hits.fetch_add(1, Ordering::SeqCst);
    let (x, y) = unsafe { (*a, *b) };
    if x < y { -1 } else if x > y { 1 } else { 0 }
}

extern "C" fn count(arg: *mut c_void) -> *mut c_void {
    for _ in 0..1000 {
        CALLS[1].fetch_add(1, Ordering::SeqCst);
        SEEN.hits.fetch_add(1, Ordering::SeqCst);
    }
    arg
}

fn main() {
    CALLS[0].fetch_add(1_000_000, Ordering::SeqCst);
    let mut v = [3u32, 1, 2];
    unsafe { qsort(v.as_mut_ptr(), v.len(), 4, by) };
    let sorted = CALLS[0].load(Ordering::SeqCst) - 1_000_000;
    println!("{v:?} {}", sorted > 0);
    CALLS[1].fetch_add(5, Ordering::SeqCst);
    let mut threads = [0u64; 2];
    let made = threads.as_mut_ptr();
    for i in 0..2 {
        assert_eq!(unsafe { pthread_create(made.add(i), std::ptr::null(), count, std::ptr::null_mut()) }, 0);
    }
    CALLS[1].fetch_add(7, Ordering::SeqCst);
    for thread in threads {
        assert_eq!(unsafe { pthread_join(thread, std::ptr::null_mut()) }, 0);
    }
    println!("{}", CALLS[1].load(Ordering::SeqCst));
    let from_c = CALLS[0].load(Ordering::SeqCst) - 1_000_000;
    println!("{} {}", SEEN.name, SEEN.hits.load(Ordering::SeqCst) - from_c);
}
