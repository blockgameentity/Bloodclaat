//! A private `repr(C)` struct of a module, filled by C through its address.

mod inner {
    use std::ffi::c_void;

    unsafe extern "C" {
        fn memset(to: *mut c_void, byte: i32, n: usize) -> *mut c_void;
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Queue {
        kind: u32,
        count: u32,
    }

    pub fn filled() -> u32 {
        let mut full = Queue { kind: 0, count: 0 };
        // SAFETY: the struct's own bytes.
        unsafe { memset((&raw mut full).cast(), 1, size_of::<Queue>()) };
        full.kind ^ full.count.wrapping_add(1)
    }
}

fn main() {
    println!("{}", inner::filled());
}
