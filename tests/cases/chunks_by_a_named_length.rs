// A list of blocks whose length is a constant, lent to a method of a trait that the key answers for, as ring's GCM.
mod ffi {
    pub(super) const BLOCK_LEN: usize = 4;
    pub(super) type Block = [u8; BLOCK_LEN];
}
use self::ffi::{BLOCK_LEN, Block};
mod chacha {
    pub const BLOCK_LEN: usize = 2;
    pub mod inner {
        pub(in super::super) const BLOCK_LEN: usize = 3;
    }
}

#[derive(Clone, Copy)]
pub struct Chunks<'a, T, const N: usize>(&'a [T]);

impl<'a, T, const N: usize> Chunks<'a, T, N> {
    fn of(all: &'a [T]) -> Self {
        Chunks(&all[..all.len() / N * N])
    }
}

pub struct Xi(u32);

pub trait UpdateBlocks {
    fn update_blocks(&self, xi: &mut Xi, input: Chunks<u8, BLOCK_LEN>);
}

pub struct Fast(u32);
pub struct Slow;

pub fn first(b: Block) -> u8 {
    b[0]
}

impl UpdateBlocks for Fast {
    fn update_blocks(&self, xi: &mut Xi, input: Chunks<u8, { BLOCK_LEN }>) {
        for b in input.0 {
            xi.0 = xi.0.wrapping_mul(self.0) + u32::from(*b);
        }
    }
}

impl UpdateBlocks for Slow {
    fn update_blocks(&self, xi: &mut Xi, input: Chunks<u8, BLOCK_LEN>) {
        xi.0 += input.0.len() as u32;
    }
}

pub struct Context<'key, K> {
    xi: Xi,
    key: &'key K,
}

impl<K: UpdateBlocks> Context<'_, K> {
    pub fn update_blocks(&mut self, input: Chunks<u8, BLOCK_LEN>) {
        self.key.update_blocks(&mut self.xi, input);
    }
}

fn sum<K: UpdateBlocks>(key: &K, all: &[u8]) -> u32 {
    let mut c = Context { xi: Xi(1), key };
    c.update_blocks(Chunks::of(all));
    c.update_blocks(Chunks::of(&all[2..]));
    c.xi.0
}

pub fn run() -> String {
    let all = [1u8, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    format!("{} {} {} {}", chacha::BLOCK_LEN + chacha::inner::BLOCK_LEN, first([7, 1, 1, 1]), sum(&Fast(31), &all), sum(&Slow, &all))
}
