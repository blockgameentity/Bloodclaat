// A part of a lent reader copied through `take`, as an archive library's `copy_to`: the count left is read
// back with `limit`, and the reader goes on where the copy stopped.
use std::io::{self, Read, Write};

fn copy_to<R: Read + ?Sized>(reader: &mut R, remaining: &mut u64, writer: &mut (impl Write + ?Sized)) -> io::Result<u64> {
    let mut rest = (&mut *reader).take(*remaining);
    let copied = io::copy(&mut rest, writer);
    *remaining = rest.limit();
    copied
}

fn main() {
    let data: Vec<u8> = (0..20000u32).map(|i| (i % 251) as u8).collect();
    let mut reader = io::Cursor::new(data);
    for wanted in [0u64, 10, 9000, 20000] {
        let mut out: Vec<u8> = Vec::new();
        let mut remaining = wanted;
        let copied = copy_to(&mut reader, &mut remaining, &mut out).unwrap();
        let sum: u64 = out.iter().map(|&b| b as u64).sum();
        println!("{wanted}: {copied} {remaining} {} {sum}", out.len());
    }
}
