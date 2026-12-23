//! Generic methods of one name in impls for arrays of two lengths.
pub trait Fill {
    fn fill<T: Copy>(t: T) -> u32;
}
impl Fill for [u8; 0] {
    fn fill<T: Copy>(_: T) -> u32 {
        4
    }
}
impl Fill for [u8; 1] {
    fn fill<T: Copy>(_: T) -> u32 {
        5
    }
}

pub fn run() -> String {
    format!("{} {}", <[u8; 0]>::fill(5u8), <[u8; 1]>::fill(5u16))
}
