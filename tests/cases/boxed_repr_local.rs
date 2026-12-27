//@ gap: call to alloc::boxed::into_raw
//! A `repr(C)` struct declared in a function may be read as memory by whoever is given its address: it stays a named gap.
use std::ffi::c_void;

fn first(context: *mut c_void) -> u32 {
    unsafe { *context.cast::<u32>() }
}

fn hand_over(n: u32) -> u32 {
    #[repr(C)]
    struct Told {
        n: u32,
        names: Vec<String>,
    }
    let at = Box::into_raw(Box::new(Told { n, names: vec!["one".to_string()] }));
    let seen = first(at.cast());
    let back = unsafe { Box::from_raw(at) };
    seen + back.names.len() as u32 + back.n
}

fn main() {
    println!("{}", hand_over(3));
}
