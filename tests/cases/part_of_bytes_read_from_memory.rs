//! A part of the bytes that a method reads from the memory of a list of whole numbers.
pub struct Accels<A> {
    accels: A,
}

impl<A: AsRef<[u32]>> Accels<A> {
    pub fn as_bytes(&self) -> &[u8] {
        let accels = self.accels.as_ref();
        unsafe { core::slice::from_raw_parts(accels.as_ptr().cast::<u8>(), accels.len() * 4) }
    }

    pub fn needles(&self, i: usize) -> &[u8] {
        let bytes = self.as_bytes();
        let offset = 4 + i * 8;
        let len = usize::from(bytes[offset]);
        &bytes[offset + 1..offset + 1 + len]
    }
}

fn bytes_of(words: &[u32]) -> &[u8] {
    unsafe { core::slice::from_raw_parts(words.as_ptr() as *const u8, words.len() * 4) }
}

/// The list is named for the last time where the bytes are made: it has to stay while they are read.
fn sum(n: u32) -> u32 {
    let words: Vec<u32> = (0..n).map(|w| w * 3).collect();
    let bytes = bytes_of(&words);
    let others: Vec<u32> = (0..n).map(|_| u32::MAX).collect();
    let all: u32 = bytes.iter().map(|b| u32::from(*b)).sum();
    all + others.len() as u32
}

fn main() {
    println!("{}", sum(8));
    let one = u32::from_le_bytes([2, b'a', b'b', 0]);
    let two = u32::from_le_bytes([1, b'z', 0, 0]);
    let owned = Accels {
        accels: vec![2, one, 0, two, 0],
    };
    println!("{:?} {:?}", owned.needles(0), owned.needles(1));
    let lent = Accels {
        accels: &owned.accels[..],
    };
    println!("{}", lent.needles(0).len() + lent.as_bytes().len());
}
