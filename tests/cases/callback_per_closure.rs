//@ gap: C function pointer to each for one type of closure
// A C callback made for each type of closure: C has one address for a function, and Blood no closure
// that lies in memory.
use std::ffi::c_void;

unsafe extern "C" {
    fn dl_iterate_phdr(callback: extern "C" fn(*mut c_void, usize, *mut c_void) -> i32, data: *mut c_void) -> i32;
}

extern "C" fn each<F: FnMut(usize) -> i32>(_info: *mut c_void, size: usize, data: *mut c_void) -> i32 {
    let f = unsafe { &mut *data.cast::<F>() };
    f(size)
}

fn objects<F: FnMut(usize) -> i32>(mut f: F) -> i32 {
    unsafe { dl_iterate_phdr(each::<F>, (&raw mut f).cast()) }
}

fn main() {
    let mut seen = 0;
    let last = objects(|size| {
        seen += 1;
        (size > 0) as i32 * 7
    });
    println!("{last} {seen}");
}
