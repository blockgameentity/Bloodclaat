//! A number read through a pointer as other bits of the same size, as `byteorder` reads them.

fn bytes_of(n: u64) -> [u8; 8] {
    // SAFETY: eight bytes either way.
    unsafe { *(&n.to_be() as *const u64 as *const [u8; 8]) }
}

fn low_of(n: u32) -> [u8; 4] {
    // SAFETY: four bytes either way.
    unsafe { *(&n as *const u32 as *const [u8; 4]) }
}

fn swap_float(n: &mut f32) {
    // SAFETY: both are four bytes.
    let int = unsafe { *(n as *const f32 as *const u32) };
    // SAFETY: as above.
    *n = unsafe { *(&int.swap_bytes() as *const u32 as *const f32) };
}

fn signed(n: f64) -> i64 {
    // SAFETY: both are eight bytes.
    unsafe { *(&n as *const f64 as *const i64) }
}

pub fn run() -> String {
    let mut f = 1.5f32;
    swap_float(&mut f);
    let once = f.to_bits();
    swap_float(&mut f);
    format!("{:?} {:?} {once} {f} {}", bytes_of(0x0102_0304_0506_0708), low_of(0x0a0b_0c0d), signed(-2.0))
}
