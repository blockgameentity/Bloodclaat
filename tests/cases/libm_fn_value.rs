//! `f64::acos` and its like named as a value and called, in a function C calls on a thread of its own: the call is the
//! method itself.
use std::ffi::c_void;
use std::sync::atomic::{AtomicU64, Ordering};

static OUT: AtomicU64 = AtomicU64::new(0);

unsafe extern "C" {
    fn pthread_create(thread: *mut u64, attr: *const c_void, start: extern "C" fn(*mut c_void) -> *mut c_void, arg: *mut c_void) -> i32;
    fn pthread_join(thread: u64, answer: *mut *mut c_void) -> i32;
}

macro_rules! unary {
    ($($name:ident => $host:path),* $(,)?) => {
        $(
            extern "C" fn $name(x: f64) -> f64 {
                let f: fn(f64) -> f64 = $host;
                f(x)
            }
        )*
    };
}

unary!(my_acos => f64::acos, my_log => f64::ln, my_cbrt => f64::cbrt);

extern "C" fn run(arg: *mut c_void) -> *mut c_void {
    OUT.store(my_acos(0.5).to_bits(), Ordering::SeqCst);
    arg
}

fn main() {
    let mut thread = 0u64;
    assert_eq!(unsafe { pthread_create(&mut thread, std::ptr::null(), run, std::ptr::null_mut()) }, 0);
    assert_eq!(unsafe { pthread_join(thread, std::ptr::null_mut()) }, 0);
    println!("{} {} {}", f64::from_bits(OUT.load(Ordering::SeqCst)), my_log(10.0), my_cbrt(27.0));
    let f: fn(f32) -> f32 = f32::sin;
    println!("{} {}", f(1.0), f(2.0));
}
