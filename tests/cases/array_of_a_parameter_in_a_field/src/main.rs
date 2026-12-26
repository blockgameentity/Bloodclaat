// A list as long as a parameter says, in a struct over that parameter, as `block_buffer`'s `BlockBuffer`.
use generic_array::typenum::{U4, U8};
use generic_array::{ArrayLength, GenericArray};
use std::marker::PhantomData;

type Block<Size> = GenericArray<u8, Size>;
type Four = Block<U4>;

trait Kind {
    const LAZY: bool;
}

#[derive(Debug, Default)]
struct Eager;

impl Kind for Eager {
    const LAZY: bool = false;
}

struct Buffer<Size: ArrayLength<u8>, K: Kind> {
    held: Block<Size>,
    pos: u8,
    _kind: PhantomData<K>,
}

impl<Size: ArrayLength<u8>, K: Kind> Buffer<Size, K> {
    fn over(held: Block<Size>) -> Self {
        Buffer { held, pos: 0, _kind: PhantomData }
    }
}

impl<Size: ArrayLength<u8>, K: Kind> Buffer<Size, K> {
    fn put(&mut self, byte: u8) -> bool {
        self.held[self.pos as usize] = byte;
        self.pos += 1;
        let full = self.pos as usize == self.held.len();
        if full {
            self.pos = 0;
        }
        full && !K::LAZY
    }
}

fn sum(of: &Four) -> u32 {
    of.iter().map(|b| *b as u32).sum()
}

fn main() {
    let mut four: Buffer<U4, Eager> = Buffer::over(Four::default());
    let mut eight: Buffer<U8, Eager> = Buffer::over(GenericArray::clone_from_slice(&[7; 8]));
    for i in 0..9u8 {
        println!("{i}: {} {}", four.put(i), eight.put(i * 2));
    }
    println!("{}", sum(&four.held));
    println!("{:?} at {}", four.held, four.pos);
    println!("{:?} at {}", eight.held, eight.pos);
}
