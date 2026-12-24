use std::mem::MaybeUninit;

#[repr(transparent)]
#[derive(Clone, Copy)]
struct Padding<T: Copy>(MaybeUninit<T>);

#[repr(C)]
#[derive(Clone, Copy)]
struct Stat {
    mode: u32,
    pad: Padding<u32>,
    size: u64,
    spare: Padding<[i64; 3]>,
    tail: u32,
}

unsafe extern "C" {
    fn memset(at: *mut Stat, byte: i32, len: usize) -> *mut Stat;
    fn memcpy(to: *mut Stat, from: *const Stat, len: usize) -> *mut Stat;
}

pub fn run() -> String {
    let mut a: Stat = unsafe { std::mem::zeroed() };
    a.mode = 7;
    unsafe { memset(&mut a, 1, size_of::<Stat>()) };
    let mut b: Stat = unsafe { std::mem::zeroed() };
    unsafe { memcpy(&mut b, &a, size_of::<Stat>()) };
    format!("{} {} {} {}", b.mode, b.size, b.tail, size_of::<Stat>())
}
