//! A function C calls on a thread of its own spawns a thread; `main` sees what both added.
use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, Ordering};

static DONE: AtomicU32 = AtomicU32::new(0);

unsafe extern "C" {
    fn pthread_create(thread: *mut u64, attr: *const c_void, start: extern "C" fn(*mut c_void) -> *mut c_void, arg: *mut c_void) -> i32;
    fn pthread_join(thread: u64, answer: *mut *mut c_void) -> i32;
}

extern "C" fn start(arg: *mut c_void) -> *mut c_void {
    let worker = std::thread::spawn(|| {
        DONE.fetch_add(10, Ordering::SeqCst);
        3u32
    });
    let got = worker.join().unwrap();
    DONE.fetch_add(got, Ordering::SeqCst);
    arg
}

fn main() {
    let mut thread = 0u64;
    assert_eq!(unsafe { pthread_create(&mut thread, std::ptr::null(), start, std::ptr::null_mut()) }, 0);
    assert_eq!(unsafe { pthread_join(thread, std::ptr::null_mut()) }, 0);
    start(std::ptr::null_mut());
    println!("{}", DONE.load(Ordering::SeqCst));
}
