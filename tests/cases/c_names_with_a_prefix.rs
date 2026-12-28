//! C functions named otherwise than in Rust: by a macro that puts a prefix before each, at the top and in a body, and two
//! of one name in Rust that are two functions in C, one with LLVM's mark for a name that stands as it is.
use std::ffi::{c_char, c_int};

macro_rules! named {
    ($name:expr, $($item:tt)*) => { #[link_name = $name] $($item)* };
}

macro_rules! prefixed_extern {
    ($( fn $name:ident($($arg:ident: $ty:ty),*) -> $ret:ty; )+) => {
        unsafe extern "C" { $( named! { concat!("str", stringify!($name)), fn $name($($arg: $ty),*) -> $ret; } )+ }
    };
}

prefixed_extern! {
    fn len(text: *const c_char) -> usize;
}

fn order(a: *const c_char, b: *const c_char) -> c_int {
    prefixed_extern! {
        fn cmp(a: *const c_char, b: *const c_char) -> c_int;
    }
    unsafe { cmp(a, b) }.signum()
}

mod shown {
    unsafe extern "C" {
        #[link_name = "\u{1}strncmp"]
        pub fn ncmp(a: *const std::ffi::c_char, b: *const std::ffi::c_char, n: usize) -> i32;
    }
}

fn main() {
    println!("{}", unsafe { len(c"seven".as_ptr()) });
    println!("{} {}", order(c"a".as_ptr(), c"b".as_ptr()), order(c"b".as_ptr(), c"a".as_ptr()));
    println!("{}", unsafe { shown::ncmp(c"same1".as_ptr(), c"same2".as_ptr(), 4) });
}
