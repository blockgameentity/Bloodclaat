//! `generic_array`'s array is a list of the length its type says, and `typenum`'s numbers are those.

use generic_array::GenericArray;
use generic_array::typenum::{U4, U32, Unsigned};

fn fill(seed: u8) -> GenericArray<u8, U32> {
    let mut out = GenericArray::<u8, U32>::default();
    for (i, b) in out.iter_mut().enumerate() {
        *b = seed.wrapping_add(i as u8);
    }
    out
}

fn main() {
    let a = fill(250);
    println!("{} {:?}", a.len(), &a[..8]);
    let zero: GenericArray<u32, U4> = Default::default();
    println!("{:?}", zero.as_slice());
    let mut four = GenericArray::<u8, U4>::clone_from_slice(b"abcd");
    let copy = four;
    four[0] = b'z';
    println!("{:?} {:?}", copy.as_slice(), four.as_slice());
    let lent: &GenericArray<u8, U4> = GenericArray::from_slice(&a[4..8]);
    println!("{}", lent.iter().map(|&b| b as u32).sum::<u32>());
    println!("{} {}", U32::USIZE, <U4 as Unsigned>::to_u64());
    println!("{}", four == copy);
    let plain: [u8; 32] = a.into();
    let back: GenericArray<u8, U4> = [1u8, 2, 3, 4].into();
    println!("{:?} {:?}", &plain[28..], back.as_slice());
    // The wrong length stops the program, so it is asked last.
    let wrong = GenericArray::<u8, U4>::clone_from_slice(&a[..3]);
    println!("{}", wrong.len());
}
