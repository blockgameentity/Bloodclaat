//! `hybrid_array`'s array is a list of the length its type says, as `generic_array`'s is, also in a struct
//! generic over the length, as block-buffer's `BlockBuffer` and digest's outputs have it.

use hybrid_array::typenum::{Unsigned, U3, U4, U8};
use hybrid_array::{Array, ArraySize};

#[derive(Clone)]
struct Buffer<N: ArraySize> {
    held: Array<u8, N>,
    pos: usize,
}

impl<N: ArraySize> Buffer<N> {
    fn new() -> Self {
        Buffer { held: Array::default(), pos: 0 }
    }
    fn put(&mut self, mut data: &[u8], sum: &mut u64) {
        while !data.is_empty() {
            let n = (N::USIZE - self.pos).min(data.len());
            self.held[self.pos..self.pos + n].copy_from_slice(&data[..n]);
            self.pos += n;
            data = &data[n..];
            if self.pos == N::USIZE {
                *sum = add(*sum, &self.held);
                self.pos = 0;
            }
        }
    }
    fn end(mut self) -> Array<u8, N> {
        for b in self.held[self.pos..].iter_mut() {
            *b = 0;
        }
        self.held
    }
}

fn add<N: ArraySize>(sum: u64, block: &Array<u8, N>) -> u64 {
    block.iter().fold(sum, |s, b| s * 31 + *b as u64)
}

fn filled(seed: u8) -> Array<u8, U8> {
    let mut out = Array::<u8, U8>::default();
    for (i, b) in out.iter_mut().enumerate() {
        *b = seed.wrapping_add(i as u8);
    }
    out
}

#[derive(Debug)]
struct Named {
    of: Option<Array<u8, U4>>,
}

fn shown<T: std::fmt::Debug>(t: &T) -> String {
    format!("<{t:?}>")
}

/// Both ways between an `Array` and the array of its length, in what a function answers.
fn back_and_forth(from: [u16; 3]) -> [u16; 3] {
    let list: Array<u16, U3> = from.into();
    list.into()
}

fn told(all: [u16; 3]) -> u16 {
    all[0] * 100 + all[1] * 10 + all[2]
}

fn main() {
    let mut buffer = Buffer::<U4>::new();
    let mut sum = 0;
    buffer.put(b"hello, world!!", &mut sum);
    println!("{sum} {:?}", buffer.end());

    let a = filled(250);
    println!("{} {:?} {:?}", a.len(), &a[..3], a.as_slice());
    println!("{:?} {}", told(back_and_forth([1, 2, 3])), told([4; 3]));
    let zero: Array<u32, U4> = Default::default();
    println!("{:?} {}", zero, U8::USIZE);
    let mut four: Array<u8, U4> = Array([1, 2, 3, 4]);
    let copy = four;
    four[0] = 9;
    println!("{:?} {:?} {}", copy, four, copy == four);
    let plain: [u8; 8] = a.into();
    let back: Array<u8, U4> = [5u8, 6, 7, 8].into();
    println!("{:?} {:?}", plain, back.as_slice());
    let lent: &Array<u8, U4> = (&plain[2..6]).try_into().unwrap();
    println!("{:?} {}", lent, <&Array<u8, U4>>::try_from(&plain[..3]).is_err());
    println!("{:?} {} {}", Named { of: Some(four) }, shown(&four), shown(&vec![four]));
    println!("{:#?}", four);
}
