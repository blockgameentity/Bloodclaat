//! A function C calls that reads the environment, the file system, the process and the clock.
use std::ffi::c_int;

unsafe extern "C" {
    fn qsort(base: *mut u8, n: usize, size: usize, compare: extern "C" fn(*const u8, *const u8) -> c_int);
}

extern "C" fn compare(a: *const u8, b: *const u8) -> c_int {
    let unset = std::env::var("CALLBACK_HOST_SERVICES_UNSET").is_err();
    let root = std::path::Path::new("/").exists();
    let started = std::time::Instant::now();
    let pid = std::process::id();
    assert!(unset && root && pid > 0 && started.elapsed().as_secs() < 60);
    unsafe { c_int::from(*a) - c_int::from(*b) }
}

fn main() {
    let mut values = [3u8, 1, 2];
    unsafe { qsort(values.as_mut_ptr(), values.len(), 1, compare) };
    println!("{values:?}");
}
