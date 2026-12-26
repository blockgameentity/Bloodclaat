//! An array as the slice that a trait's method, or a generic function's bytes, are taken of.
trait SameAs {
    fn same(&self, other: &Self) -> bool;
}

impl SameAs for u8 {
    fn same(&self, other: &u8) -> bool {
        self ^ other == 0
    }
}

impl<T: SameAs> SameAs for [T] {
    fn same(&self, other: &[T]) -> bool {
        self.len() == other.len() && self.iter().zip(other).all(|(a, b)| a.same(b))
    }
}

#[derive(Default)]
struct Sum {
    total: u64,
}

impl Sum {
    fn update(&mut self, data: impl AsRef<[u8]>) {
        self.add(data.as_ref());
        for b in data.as_ref().chunks(3) {
            self.total += b.len() as u64;
        }
    }
    fn add(&mut self, data: &[u8]) {
        for b in data {
            self.total = self.total.wrapping_mul(31) + u64::from(*b);
        }
    }
}

fn tag(message: &[u8]) -> [u8; 4] {
    let mut pad = [0x36u8; 8];
    for i in 0..3 {
        pad[i] ^= 9;
    }
    let mut sum = Sum::default();
    sum.update(pad);
    sum.update(message);
    sum.update(message.to_vec());
    sum.update(&pad);
    (sum.total as u32).to_be_bytes()
}

fn main() {
    let made = tag(b"abc");
    let expected: Vec<u8> = made.to_vec();
    println!("{made:?} {}", made.as_slice().same(expected.as_slice()));
    println!("{}", made.as_slice().same(&expected[1..]));
}
