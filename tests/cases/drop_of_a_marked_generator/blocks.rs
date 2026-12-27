//! A generator of random blocks as chacha20 and rand_core have it: its rounds are a type with a constant.
use std::marker::PhantomData;

pub trait Rounds: Copy {
    const COUNT: usize;
}

#[derive(Copy, Clone, Debug)]
pub struct R8;

impl Rounds for R8 {
    const COUNT: usize = 4;
}

#[derive(Copy, Clone, Debug)]
pub struct R20;

impl Rounds for R20 {
    const COUNT: usize = 10;
}

pub trait Generator {
    type Output;
    fn generate(&mut self, output: &mut Self::Output);
    fn drop(&mut self, output: &mut Self::Output) {
        let _ = output;
    }
}

pub struct Core<R: Rounds> {
    state: [u32; 4],
    rounds: PhantomData<R>,
}

impl<R: Rounds> Core<R> {
    pub fn new(seed: u32) -> Self {
        Core { state: [seed, 1, 2, 3], rounds: PhantomData }
    }
}

impl<R: Rounds> Generator for Core<R> {
    type Output = [u32; 4];
    fn generate(&mut self, output: &mut [u32; 4]) {
        for _ in 0..R::COUNT {
            for i in 0..4 {
                self.state[i] = self.state[i].rotate_left(7) ^ self.state[(i + 1) % 4].wrapping_add(0x9e37);
            }
        }
        *output = self.state;
    }
    fn drop(&mut self, output: &mut [u32; 4]) {
        *output = [0; 4];
    }
}

pub struct BlockRng<G: Generator> {
    results: G::Output,
    pub core: G,
}

impl<G: Generator<Output = [u32; 4]>> BlockRng<G> {
    pub fn new(core: G) -> Self {
        BlockRng { results: [0; 4], core }
    }
    pub fn next(&mut self) -> u32 {
        self.core.generate(&mut self.results);
        self.results[0]
    }
}

impl<G: Generator> Drop for BlockRng<G> {
    fn drop(&mut self) {
        self.core.drop(&mut self.results);
    }
}

pub struct Rng8 {
    core: BlockRng<Core<R8>>,
}

pub struct Rng20 {
    core: BlockRng<Core<R20>>,
}

impl Rng8 {
    pub fn new(seed: u32) -> Self {
        Rng8 { core: BlockRng::new(Core::new(seed)) }
    }
    pub fn next(&mut self) -> u32 {
        self.core.next()
    }
}

impl Rng20 {
    pub fn new(seed: u32) -> Self {
        Rng20 { core: BlockRng::new(Core::new(seed)) }
    }
    pub fn next(&mut self) -> u32 {
        self.core.next()
    }
}
