//@ gap: RawBorrow
// A context that C still reads after the call that gave it: the thread runs until it is joined.
use std::ffi::c_void;

unsafe extern "C" {
    fn pthread_create(thread: *mut u64, attr: *const u8, start: extern "C" fn(*mut c_void) -> *mut c_void, arg: *mut c_void) -> i32;
    fn pthread_join(thread: u64, out: *mut *mut c_void) -> i32;
}

struct Work { sum: u32, items: Vec<u32> }

extern "C" fn run(arg: *mut c_void) -> *mut c_void {
    let work = unsafe { &mut *(arg as *mut Work) };
    work.sum = work.items.iter().sum();
    std::ptr::null_mut()
}

fn main() {
    let mut work = Work { sum: 0, items: vec![1, 2, 3] };
    let mut thread = 0u64;
    unsafe {
        pthread_create(&mut thread, std::ptr::null(), run, (&raw mut work).cast());
        pthread_join(thread, std::ptr::null_mut());
    }
    println!("{}", work.sum);
}
