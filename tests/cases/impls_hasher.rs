//! A `Hasher` written by hand and driven by explicit calls.
use std::hash::Hasher;

struct Sum {
    total: u64,
    writes: u32,
}

impl Hasher for Sum {
    fn finish(&self) -> u64 {
        self.total
    }
    fn write(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.total = self.total.wrapping_mul(31).wrapping_add(*b as u64);
        }
        self.writes += 1;
    }
    fn write_u32(&mut self, v: u32) {
        self.total = self.total.wrapping_add(v as u64);
    }
}

fn main() {
    let mut h = Sum { total: 0, writes: 0 };
    h.write(b"abc");
    h.write_u32(7);
    h.write(&[1, 2]);
    println!("{} {}", h.finish(), h.writes);
}
