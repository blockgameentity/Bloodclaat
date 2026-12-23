use std::ffi::c_void;

unsafe extern "C" {
    fn memcpy(to: *mut c_void, from: *const c_void, n: usize) -> *mut c_void;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Features {
    pub kind: u32,
    pub on: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Query {
    pub kind: u32,
    pub next: *mut c_void,
}

fn answer(query: &Query, from: &[u32; 2]) {
    unsafe {
        memcpy(query.next, from.as_ptr().cast(), 8);
    }
}

fn noise(n: u32) -> u32 {
    let other = Features { kind: n, on: n };
    other.kind + other.on
}

fn main() {
    let mut query = Query { kind: 1, next: std::ptr::null_mut() };
    let mut features = Features { kind: 0, on: 0 };
    features.kind = 3;
    query.next = std::ptr::from_mut(&mut features).cast();
    println!("{}", noise(9));
    answer(&query, &[10, 11]);
    println!("{} {}", features.kind, features.on);

    let mut second = Features { kind: 5, on: 6 };
    query.next = &raw mut second as *mut c_void;
    answer(&query, &[20, 21]);
    println!("{} {}", second.kind, second.on);
    let read = std::ptr::from_ref(&second);
    println!("{}", unsafe { (*read).on });
}
