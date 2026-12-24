// An `Option<&T>` of a C struct made into a pointer by a trait method, and given to C: null for
// `None`, the lent struct's own address for `Some`, which C reads before the borrow ends.
use std::ffi::c_void;

#[repr(C)]
#[derive(Clone, Copy)]
struct Callbacks {
    a: u64,
    b: u64,
}

trait RawPtr<T> {
    fn as_raw_ptr(&self) -> *const T;
}

impl<'r, T> RawPtr<T> for Option<&'r T> {
    fn as_raw_ptr(&self) -> *const T {
        match *self {
            Some(inner) => inner,
            _ => ::core::ptr::null(),
        }
    }
}

unsafe extern "C" {
    fn memcpy(to: *mut u8, from: *const Callbacks, len: usize) -> *mut c_void;
}

unsafe extern "C" fn total(p: *const Callbacks, times: u64) -> u64 {
    if p.is_null() {
        return 7;
    }
    unsafe { ((*p).a + (*p).b) * times }
}

struct Device {
    total: unsafe extern "C" fn(*const Callbacks, u64) -> u64,
    held: u64,
}

impl Device {
    fn create(&mut self, callbacks: Option<&Callbacks>) -> u64 {
        let answer = unsafe { (self.total)(callbacks.as_raw_ptr(), 2) };
        self.held += answer;
        answer
    }
}

fn copied(callbacks: Option<&Callbacks>) -> [u8; 16] {
    let mut out = [0u8; 16];
    if callbacks.is_some() {
        unsafe { memcpy(out.as_mut_ptr(), callbacks.as_raw_ptr(), 16) };
    }
    out
}

fn main() {
    let mut d = Device { total, held: 0 };
    let mut c = Callbacks { a: 3, b: 4 };
    println!("{}", d.create(Some(&c)));
    println!("{}", d.create(None));
    c.a = 100;
    println!("{}", d.create(Some(&c)));
    println!("{}", d.held);
    println!("{:?}", copied(Some(&c)));
    println!("{:?}", copied(None));
    callbacks::run();
}

// A struct of function pointers, as `VkAllocationCallbacks`, which Blood lays out otherwise.
mod callbacks {
    use super::RawPtr;
    use std::ffi::c_void;

    type Free = Option<unsafe extern "C" fn(u64) -> u64>;

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct Allocator {
        pub user: *mut c_void,
        pub alloc: Free,
        pub free: Free,
        pub size: u64,
    }

    unsafe extern "C" fn twice(x: u64) -> u64 {
        x * 2
    }

    unsafe extern "C" {
        // Reads the struct into words, so that the case sees each field as C does.
        #[link_name = "memcpy"]
        fn words(to: *mut u64, from: *const Allocator, len: usize) -> *mut c_void;
    }

    pub fn run() {
        let a = Allocator { user: std::ptr::null_mut(), alloc: Some(twice), free: None, size: 21 };
        let given: Option<&Allocator> = Some(&a);
        let none: Option<&Allocator> = None;
        let mut out = [9u64; 4];
        unsafe { words(out.as_mut_ptr(), given.as_raw_ptr(), 32) };
        println!("{} {} {} {}", out[0], out[1] != 0, out[2], out[3]);
        unsafe { words(out.as_mut_ptr(), none.as_raw_ptr(), 0) };
        println!("{}", out[3]);
    }
}
