// Enums that C gives a Rust callback and takes back from it, and one-integer `repr(C)` structs
// passed by value.

use std::ffi::c_void;

#[repr(i32)]
#[derive(Debug, Clone, Copy)]
enum Order {
    Less = -1,
    Equal = 0,
    Greater = 1,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Cookie {
    sequence: u32,
}

unsafe extern "C" {
    fn qsort(base: *mut c_void, n: usize, size: usize, compare: unsafe extern "C" fn(*const c_void, *const c_void) -> Order);
    #[link_name = "abs"]
    fn cookie_abs(c: Cookie) -> Cookie;
}

unsafe extern "C" fn compare(a: *const c_void, b: *const c_void) -> Order {
    let (a, b) = unsafe { (*a.cast::<u32>(), *b.cast::<u32>()) };
    if a < b {
        Order::Less
    } else if a > b {
        Order::Greater
    } else {
        Order::Equal
    }
}

fn main() {
    let mut numbers = [5u32, 1, 4, 1, 3];
    unsafe { qsort(numbers.as_mut_ptr().cast(), numbers.len(), 4, compare) };
    println!("{numbers:?}");
    let back = unsafe { cookie_abs(Cookie { sequence: 7 }) };
    println!("{}", back.sequence);
}
