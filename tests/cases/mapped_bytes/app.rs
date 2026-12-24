//! Headers read from bytes as the program reads a PE image and a pipeline record.

use zerocopy::byteorder::little_endian::{U16, U32, U64};
use zerocopy::{FromBytes, IntoBytes};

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
zerocopy::checked!(DosHeader);
zerocopy::checked!(Coff);

// A struct with padding, held at an odd place.
#[derive(Clone, Copy)]
#[repr(C)]
struct Padded {
    tag: u8,
    count: u32,
}

#[derive(Clone, Copy)]
#[repr(C, packed)]
struct Outer {
    first: u8,
    inner: Padded,
}

// SAFETY: the stand-in asks no more; the case reads only whole values.
unsafe impl zerocopy::Plain for Outer {}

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

fn total(bytes: &[u8]) -> u64 {
    bytes.iter().map(|&b| u64::from(b)).sum()
}

fn written(bytes: &[u8]) -> Option<()> {
    let (coff, _) = Coff::ref_from_prefix(&bytes[10..]).map_err(|_| 1).ok()?;
    println!("{:?} {}", coff.as_bytes(), total(coff.as_bytes()));
    let mut room = vec![0u8; 16];
    let whole = coff.write_to(&mut room).is_ok();
    println!("{whole} {room:?}");
    let front = coff.write_to_prefix(&mut room).is_ok();
    println!("{front} {room:?}");
    let back = coff.write_to_suffix(&mut room).is_ok();
    println!("{back} {room:?}");
    let at = U32::new(0x0403_0201);
    let inner = at.write_to(&mut room[5..9]).is_ok();
    println!("{inner} {room:?}");
    Some(())
}

fn ends(bytes: &[u8]) -> Option<()> {
    let (first, rest) = U16::read_from_prefix(bytes).map_err(|_| 1).ok()?;
    println!("{} {}", first.get(), rest.len());
    let (before, last) = U16::read_from_suffix(bytes).map_err(|_| 1).ok()?;
    println!("{} {}", last.get(), before.len());
    let (ahead, end) = Coff::ref_from_suffix(bytes).map_err(|_| 1).ok()?;
    println!("{} {}", end.bias, ahead.len());
    Some(())
}

fn main() {
    let image_bytes = image();
    println!("{:?} {:?}", written(&image_bytes), ends(&image_bytes));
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
    let held: Vec<u8> = vec![7, 8, 0, 0, 0, 1, 2, 0, 0];
    if let Ok(outer) = Outer::read_from_bytes(&held) {
        let inner = outer.inner;
        println!("{} {} {}", outer.first, inner.tag, inner.count);
    }
}
