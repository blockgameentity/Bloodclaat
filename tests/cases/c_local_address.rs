unsafe extern "C" {
    fn memset(at: *mut u8, byte: i32, len: usize) -> *mut u8;
    fn memcpy(to: *mut u8, from: *const u8, len: usize) -> *mut u8;
    fn memcmp(a: *const u8, b: *const u8, len: usize) -> i32;
}

fn copied(byte: u8) -> u8 {
    let mut to = 0u8;
    unsafe { memcpy(&raw mut to, &raw const byte, 1) };
    to
}

pub fn run() -> String {
    let mut a = 0u8;
    unsafe { memset(&raw mut a, 65, 1) };
    let mut wide = 0u32;
    unsafe { memset((&raw mut wide).cast(), 2, 4) };
    let same = unsafe { memcmp(&raw const a, &raw const a, 1) };
    format!("{a} {} {wide} {same}", copied(9))
}
