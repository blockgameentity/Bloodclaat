//! Headers read from bytes as the program reads a PE image and a pipeline record.

use zerocopy::byteorder::little_endian::{U16, U32, U64};
use zerocopy::FromBytes;

#[derive(Clone, Copy)]
#[repr(C)]
struct DosHeader {
    magic: [u8; 2],
    _rest: [u8; 4],
    e_lfanew: U32,
}

#[derive(Clone, Copy)]
#[repr(C)]
struct Coff {
    machine: U16,
    base: U64,
    stamp: u8,
    bias: i8,
}

// SAFETY: bytes and numbers of them, in order.
unsafe impl zerocopy::Plain for DosHeader {}
// SAFETY: the same.
unsafe impl zerocopy::Plain for Coff {}

fn image() -> Vec<u8> {
    let mut bytes = vec![b'M', b'Z', 0, 0, 0, 0, 10, 0, 0, 0];
    bytes.extend_from_slice(&0x8664u16.to_le_bytes());
    bytes.extend_from_slice(&0x0123_4567_89ab_cdefu64.to_le_bytes());
    bytes.push(200);
    bytes.push(0xfd);
    bytes
}

fn headers(bytes: &[u8]) -> Option<u64> {
    let (dos, _) = DosHeader::ref_from_prefix(bytes).map_err(|_| 1).ok()?;
    if &dos.magic != b"MZ" {
        return None;
    }
    let at = dos.e_lfanew.get() as usize;
    let (coff, _) = Coff::ref_from_prefix(&bytes[at..]).map_err(|_| 2).ok()?;
    println!(
        "{:x} {:x} {} {} {}",
        coff.machine.get(),
        coff.base.get(),
        coff.stamp,
        coff.bias,
        size_of::<Coff>()
    );
    Some(coff.base.get() >> 32)
}

fn main() {
    let bytes = image();
    println!("{:?} {:?}", headers(&bytes), headers(&bytes[..12]));
    let whole = U32::read_from_bytes(&bytes[6..10]).ok().map(|v| v.get());
    let short = U32::read_from_bytes(&bytes[6..9]).ok().map(|v| v.get());
    let long = U64::read_from_bytes(&bytes).ok().is_none();
    println!("{whole:?} {short:?} {long}");
    println!("{}", Coff::read_from_bytes(&bytes[10..]).ok().map(|c| c.stamp).unwrap_or(0));
    let words: Vec<u32> = <[U32]>::ref_from_bytes(&bytes[2..10])
        .ok()
        .map(|words: &[U32]| words.iter().map(|w| w.get()).collect())
        .unwrap_or_default();
    let torn = <[U32]>::ref_from_bytes(&bytes[..7]).ok().is_none();
    println!("{words:?} {torn} {}", U16::new(515).get());
}
