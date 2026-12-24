//! A literal with `_` after its prefix, and an `impl` for an array too long for Blood that nothing
//! uses, as iri_string and hex write them.
trait Width {
    fn width(&self) -> usize;
}

impl Width for [u8; 2] {
    fn width(&self) -> usize {
        2
    }
}

impl Width for [u8; 4294967296] {
    fn width(&self) -> usize {
        4294967296
    }
}

fn main() {
    let bits: u8 = 0b_0001_1111;
    let hex = 0x__ff_u32;
    println!("{bits} {hex} {} {}", [0u8; 2].width(), bits & 0b_1_0000);
}
