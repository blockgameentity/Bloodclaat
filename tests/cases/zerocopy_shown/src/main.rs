//! `zerocopy`'s little-endian numbers in a header that is shown.

use zerocopy::byteorder::little_endian::{U16, U32, U64};
use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout};

#[derive(Debug, Clone, Copy, FromBytes, IntoBytes, Immutable, KnownLayout)]
#[repr(C)]
struct Header {
    machine: U16,
    sections: U16,
    size: U32,
    base: U64,
}

fn main() {
    let bytes: Vec<u8> = (1..=16).collect();
    let Ok(header) = Header::read_from_bytes(&bytes) else { return };
    println!("{header:?}");
    println!("{header:#?}");
    println!("{} {:>8}| {:08x} {}", header.machine, header.size, header.size, header.base);
    println!("{:?}", header.sections);
}
