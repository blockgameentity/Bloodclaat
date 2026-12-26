//! `const fn`s that take a number apart, which Blood does only in a running program.
pub const fn low(x: u32) -> u8 {
    x.to_le_bytes()[0]
}

pub const fn twice_low(x: u32) -> u8 {
    low(x) * 2
}

pub const BASE: u8 = low(770);

pub const fn plain(x: u32) -> u32 {
    x + 1
}
