//! Trait methods called on arrays: by an impl for every length, as zeroize's, and by one for slices
//! that Rust makes the array one for, as subtle's `ConstantTimeEq`, which looks at every element.
trait Zeroes: Copy + Default {}
impl Zeroes for u8 {}
impl Zeroes for u64 {}

trait Zeroize {
    fn zeroize(&mut self);
}

impl<Z: Zeroes> Zeroize for Z {
    fn zeroize(&mut self) {
        *self = Z::default();
    }
}

impl<Z: Zeroize, const N: usize> Zeroize for [Z; N] {
    fn zeroize(&mut self) {
        for one in self.iter_mut() {
            one.zeroize();
        }
    }
}

trait CtEq {
    fn ct_eq(&self, other: &Self) -> u8;
}

impl CtEq for u8 {
    fn ct_eq(&self, other: &u8) -> u8 {
        let x = self ^ other;
        ((x | x.wrapping_neg()) >> 7) ^ 1
    }
}

impl<T: CtEq> CtEq for [T] {
    fn ct_eq(&self, other: &[T]) -> u8 {
        if self.len() != other.len() {
            return 0;
        }
        let mut x = 1u8;
        for (a, b) in self.iter().zip(other.iter()) {
            x &= a.ct_eq(b);
        }
        x
    }
}

struct Key {
    bytes: [u8; 4],
    limbs: [u64; 3],
}

impl Key {
    fn as_bytes(&self) -> &[u8; 4] {
        &self.bytes
    }
}

impl CtEq for Key {
    fn ct_eq(&self, other: &Key) -> u8 {
        self.as_bytes().ct_eq(other.as_bytes()) & self.bytes.ct_eq(&other.bytes)
    }
}

impl Zeroize for Key {
    fn zeroize(&mut self) {
        self.bytes.zeroize();
        self.limbs.zeroize();
    }
}


trait Hex {
    fn hex(&self, from: usize) -> String;
}

impl Hex for [u8] {
    fn hex(&self, from: usize) -> String {
        self.iter().map(|b| format!("{from}:{b:02x} ")).collect()
    }
}

// The bytes of a text go to the slice's own block.
impl Hex for str {
    fn hex(&self, from: usize) -> String {
        self.as_bytes().hex(from)
    }
}

pub fn run() -> String {
    let mut a = Key { bytes: [1, 2, 3, 4], limbs: [5, 6, 7] };
    let b = Key { bytes: [1, 2, 3, 5], limbs: [5, 6, 7] };
    let c = Key { bytes: [9, 2, 3, 4], limbs: [0; 3] };
    let same = a.ct_eq(&Key { bytes: [1, 2, 3, 4], limbs: [0; 3] });
    let shown = format!("{} {} {} {}", a.ct_eq(&b), a.ct_eq(&c), same, a.bytes[..2].ct_eq(&b.bytes[..3]));
    a.zeroize();
    let mut left = [3u8; 2];
    left.zeroize();
    let shown = format!("{shown} {}{}", "ab".hex(2), a.bytes[..1].hex(3));
    format!("{shown} {:?} {:?} {left:?}", a.bytes, a.limbs)
}
