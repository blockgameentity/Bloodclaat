//! A function C calls, on a thread C started and on `main`'s, parks and unparks its own thread.
use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, Ordering};

static WOKEN: AtomicU32 = AtomicU32::new(0);

unsafe extern "C" {
    fn pthread_create(thread: *mut u64, attr: *const c_void, start: extern "C" fn(*mut c_void) -> *mut c_void, arg: *mut c_void) -> i32;
    fn pthread_join(thread: u64, answer: *mut *mut c_void) -> i32;
}

extern "C" fn wake_self(arg: *mut c_void) -> *mut c_void {
    let me = std::thread::current();
    me.unpark();
    std::thread::park();
    WOKEN.fetch_add(1, Ordering::SeqCst);
    arg
}

fn main() {
    let mut thread = 0u64;
    assert_eq!(unsafe { pthread_create(&mut thread, std::ptr::null(), wake_self, std::ptr::null_mut()) }, 0);
    assert_eq!(unsafe { pthread_join(thread, std::ptr::null_mut()) }, 0);
    wake_self(std::ptr::null_mut());
    println!("{}", WOKEN.load(Ordering::SeqCst));
}
