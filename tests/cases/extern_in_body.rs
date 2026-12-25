//! C functions declared inside the bodies that call them: plain, twice with the same name, renamed,
//! variadic and in a closure.
use std::ffi::{c_char, c_int};

fn error(x: f64) -> f64 {
    unsafe extern "C" {
        fn erf(x: f64) -> f64;
    }
    unsafe { erf(x) }
}

fn error_again(x: f64) -> f64 {
    unsafe extern "C" {
        fn erf(value: f64) -> f64;
        #[link_name = "lgamma"]
        fn log_gamma(value: f64) -> f64;
    }
    unsafe { erf(x) + log_gamma(4.0) }
}

fn formatted(n: c_int) -> String {
    unsafe extern "C" {
        fn snprintf(out: *mut c_char, len: usize, format: *const c_char, ...) -> c_int;
    }
    let mut out = [0u8; 32];
    let wrote = unsafe { snprintf(out.as_mut_ptr().cast(), out.len(), c"%d and %d".as_ptr(), n, n + 1) };
    String::from_utf8_lossy(&out[..wrote as usize]).into_owned()
}

fn main() {
    println!("{:.6} {:.6}", error(0.5), error_again(1.0));
    println!("{}", formatted(7));
    let absolute = |x: c_int| {
        unsafe extern "C" {
            fn abs(x: c_int) -> c_int;
        }
        unsafe { abs(x) }
    };
    println!("{}", absolute(-4));
}
