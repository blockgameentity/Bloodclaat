use std::ffi::c_void;

unsafe extern "C" {
    fn memset(at: *mut c_void, byte: i32, len: usize) -> *mut c_void;
    fn memcpy(to: *mut u32, from: *const u32, len: usize) -> *mut c_void;
}

struct Held {
    bytes: [u8; 8],
}

fn main() {
    let from = [1u32, 2, 3, 4];
    let mut to = [0u32; 4];
    unsafe { memcpy(&mut to[0], &from[0], 16) };
    println!("{to:?}");
    let mut held = Held { bytes: [0; 8] };
    unsafe { memset(&mut held.bytes[0] as *mut u8 as *mut c_void, 7, 8) };
    println!("{:?}", held.bytes);
    let mut some = [9u32; 4];
    unsafe { memcpy(&mut some[1], &from[2], 8) };
    println!("{some:?}");
}
