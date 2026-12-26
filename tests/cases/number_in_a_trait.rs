// A trait whose method takes a type with a number that is written as a constant, imported from
// another module, and a function that only its answer's type names, given by name.
mod base {
    pub const BLOCK: usize = 4;

    pub struct Chunks<'a, const N: usize>(&'a [u8]);

    impl<'a, const N: usize> Chunks<'a, N> {
        pub fn new(of: &'a [u8]) -> Chunks<'a, N> {
            Chunks(&of[..of.len() / N * N])
        }
        pub fn count(&self) -> usize {
            self.0.len() / N
        }
        pub fn sum(&self) -> u32 {
            self.0.iter().map(|b| *b as u32).sum()
        }
    }
}

mod user {
    use super::base::{Chunks, BLOCK};

    pub trait Update {
        fn update(&self, state: &mut [u8; BLOCK], input: Chunks<'_, BLOCK>);
        fn first(&self) -> [u8; BLOCK];
    }

    pub struct Plain(pub u8);
    pub struct Twice;

    impl Update for Plain {
        fn update(&self, state: &mut [u8; BLOCK], input: Chunks<BLOCK>) {
            state[0] = self.0;
            state[1] = input.count() as u8;
        }
        fn first(&self) -> [u8; BLOCK] {
            [self.0; BLOCK]
        }
    }

    impl Update for Twice {
        fn update(&self, state: &mut [u8; BLOCK], input: Chunks<BLOCK>) {
            state[3] = (input.sum() * 2) as u8;
        }
        fn first(&self) -> [u8; BLOCK] {
            [2; BLOCK]
        }
    }

    pub fn run<U: Update>(by: &U, data: &[u8]) -> [u8; BLOCK] {
        let mut state = by.first();
        by.update(&mut state, Chunks::new(data));
        state
    }
}

struct Mismatch(usize);

fn impossible<T>(Mismatch(n): Mismatch) -> T {
    panic!("a length of {n}")
}

fn halves(xs: &[u8]) -> Result<(), Mismatch> {
    if xs.len() % 2 == 0 { Ok(()) } else { Err(Mismatch(xs.len())) }
}

fn half(xs: &[u8]) -> Result<usize, Mismatch> {
    halves(xs).map(|()| xs.len() / 2)
}

fn main() {
    println!("{:?}", user::run(&user::Plain(9), &[1, 2, 3, 4, 5, 6, 7, 8, 9]));
    println!("{:?}", user::run(&user::Twice, &[1, 2, 3, 4, 5]));
    halves(&[1, 2]).unwrap_or_else(impossible);
    let n = half(&[1, 2, 3, 4]).unwrap_or_else(impossible::<usize>);
    println!("{n}");
}
