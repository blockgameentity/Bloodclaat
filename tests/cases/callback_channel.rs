//! A function C calls, on the thread that called C and on one C started, sends on a channel that `main` reads.
use std::ffi::c_void;
use std::sync::mpsc::{Sender, channel};
use std::sync::{Mutex, OnceLock};

static TO_MAIN: OnceLock<Mutex<Sender<u64>>> = OnceLock::new();

unsafe extern "C" {
    fn pthread_create(thread: *mut u64, attr: *const c_void, start: extern "C" fn(*mut c_void) -> *mut c_void, arg: *mut c_void) -> i32;
    fn pthread_join(thread: u64, answer: *mut *mut c_void) -> i32;
}

fn send(n: u64) {
    if let Some(to) = TO_MAIN.get() {
        to.lock().unwrap().send(n).unwrap();
    }
}

extern "C" fn count(arg: *mut c_void) -> *mut c_void {
    for n in 0..100 {
        send(n);
    }
    arg
}

fn main() {
    let (to, from) = channel::<u64>();
    assert!(TO_MAIN.set(Mutex::new(to)).is_ok());
    let mut thread = 0u64;
    assert_eq!(unsafe { pthread_create(&mut thread, std::ptr::null(), count, std::ptr::null_mut()) }, 0);
    assert_eq!(unsafe { pthread_join(thread, std::ptr::null_mut()) }, 0);
    count(std::ptr::null_mut());
    let (mut many, mut all) = (0u32, 0u64);
    while let Ok(n) = from.try_recv() {
        many += 1;
        all += n;
    }
    println!("{many} {all}");
}
