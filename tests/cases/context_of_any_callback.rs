// A struct of Rust's own given to a C function that no list names, as the context its callback gets.
use std::ffi::c_void;

unsafe extern "C" {
    fn bsearch(key: *const c_void, base: *const u32, n: usize, size: usize, compare: extern "C" fn(*mut c_void, *const u32) -> i32) -> *const u32;
}

struct Wanted { value: u32, seen: Vec<u32>, name: String }

extern "C" fn compare(key: *mut c_void, at: *const u32) -> i32 {
    let wanted = unsafe { &mut *(key as *mut Wanted) };
    let here = unsafe { *at };
    wanted.seen.push(here);
    wanted.name.push('.');
    wanted.value as i32 - here as i32
}

fn look(list: &[u32], value: u32) -> (bool, Vec<u32>, String) {
    let mut wanted = Wanted { value, seen: Vec::new(), name: format!("{value}") };
    let at = unsafe { bsearch((&raw mut wanted).cast(), list.as_ptr(), list.len(), 4, compare) };
    (!at.is_null(), wanted.seen, wanted.name)
}

fn main() {
    let list = [2, 3, 5, 7, 11, 13, 17];
    for value in [7, 3, 6, 40] {
        let (found, seen, name) = look(&list, value);
        println!("{found} {seen:?} {name}");
    }
}
