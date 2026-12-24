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
}
