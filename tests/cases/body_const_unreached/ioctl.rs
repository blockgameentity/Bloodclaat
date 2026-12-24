//! A function nothing calls, with a `const` of its own that calls a `const fn` nothing else calls,
//! as alsa's ioctl wrappers are in a program that uses other parts of it.
pub const fn make_request(dir: u64, nr: u8) -> u64 {
    dir << 30 | nr as u64
}

pub fn channel_info() -> u64 {
    const REQUEST: u64 = make_request(2, 0x32);
    REQUEST
}

pub fn used() -> u64 {
    7
}
