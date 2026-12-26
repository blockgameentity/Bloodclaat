// A constant of reference type made by calls that answer by value, as percent_encoding's sets.
struct Set {
    mask: [u32; 4],
}

const EMPTY: &Set = &Set { mask: [0; 4] };

impl Set {
    const fn add(&self, byte: u8) -> Self {
        let mut mask = self.mask;
        mask[byte as usize / 32] |= 1 << (byte % 32);
        Set { mask }
    }
    const fn contains(&self, byte: u8) -> bool {
        self.mask[byte as usize / 32] & (1 << (byte % 32)) != 0
    }
}

const FRAGMENT: &Set = &EMPTY.add(b' ').add(b'"').add(b'<');
const PATH: &Set = &FRAGMENT.add(b'#').add(b'?');

fn count(set: &'static Set) -> usize {
    (0..128).filter(|b| set.contains(*b)).count()
}

fn main() {
    println!("{} {} {}", count(EMPTY), count(FRAGMENT), count(PATH));
    println!("{} {}", FRAGMENT.contains(b'#'), PATH.contains(b'#'));
}
