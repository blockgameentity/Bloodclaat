// A `Hasher` that writes only `write` and is given numbers: the trait's own `write_u8` and its kin hand their bytes to
// `write`, a signed one by way of the unsigned.
use std::hash::Hasher;

struct Fnv(u64);

impl Hasher for Fnv {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.0 = (self.0 ^ u64::from(*b)).wrapping_mul(0x100000001b3);
        }
    }
}

/// Has a `write_u16` of its own, which `write_i16` comes to.
struct Counted {
    bytes: usize,
    shorts: Vec<u16>,
}

impl Hasher for Counted {
    fn finish(&self) -> u64 {
        self.bytes as u64
    }
    fn write(&mut self, bytes: &[u8]) {
        self.bytes += bytes.len();
    }
    fn write_u16(&mut self, n: u16) {
        self.shorts.push(n);
    }
}

fn next(seen: &mut Vec<u8>) -> u8 {
    seen.push(seen.len() as u8 + 1);
    seen.len() as u8
}

fn feed(h: &mut Fnv, labels: &[&str]) {
    for l in labels {
        h.write(l.as_bytes());
        h.write_u8(255);
    }
}

fn main() {
    let mut h = Fnv(0xcbf29ce484222325);
    feed(&mut h, &["route", "method"]);
    println!("{:x}", h.finish());
    let mut seen = Vec::new();
    h.write_u8(next(&mut seen));
    h.write_u16(0x1234);
    h.write_u32(7);
    h.write_u64(1 << 40);
    h.write_u128(1 << 100);
    h.write_usize(9);
    println!("{:x} {:?}", h.finish(), seen);
    h.write_i8(-1);
    h.write_i16(-2);
    h.write_i32(-3);
    h.write_i64(-4);
    h.write_i128(-5);
    h.write_isize(-6);
    println!("{:x}", h.finish());
    let mut c = Counted { bytes: 0, shorts: Vec::new() };
    c.write_i16(-2);
    c.write_u16(3);
    c.write_u64(5);
    c.write_i8(1);
    println!("{} {:?}", c.finish(), c.shorts);
}
