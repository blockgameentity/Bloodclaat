// Implementers of a trait that differ by numbers, written as constants in one place and as they are in another.
use std::fmt::{self, Debug, Formatter};

const SHORT: usize = 2;
const LONG: usize = 3;
const WIDE: usize = 4;

trait Suite: Debug + Send + Sync {
    fn sizes(&self) -> (usize, usize);
    fn open(&self) -> Box<dyn Opener>;
}

trait Opener: Debug {
    fn step(&mut self) -> u32;
}

struct Lib<const K: usize, const H: usize> {
    id: u32,
}

struct Open<const K: usize, const H: usize> {
    key: [u8; K],
    at: u32,
}

impl<const K: usize, const H: usize> Lib<K, H> {
    fn fresh(&self) -> Open<K, H> {
        Open { key: [self.id as u8; K], at: H as u32 }
    }
}

impl<const K: usize, const H: usize> Suite for Lib<K, H> {
    fn sizes(&self) -> (usize, usize) {
        (K, H)
    }
    fn open(&self) -> Box<dyn Opener> {
        Box::new(self.fresh())
    }
}

impl<const K: usize, const H: usize> Debug for Lib<K, H> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "Lib{}<{K}, {H}>", self.id)
    }
}

impl<const K: usize, const H: usize> Opener for Open<K, H> {
    fn step(&mut self) -> u32 {
        self.at += 1;
        self.at
    }
}

impl<const K: usize, const H: usize> Drop for Open<K, H> {
    fn drop(&mut self) {
        println!("closed {:?}", self.key);
    }
}

impl<const K: usize, const H: usize> Debug for Open<K, H> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "Open at {}", self.at)
    }
}

static FIRST: &Lib<SHORT, WIDE> = &Lib { id: 1 };
static SECOND: &Lib<LONG, WIDE> = &Lib { id: 2 };
static THIRD: &Lib<2, 4> = &Lib { id: 3 };
static ALL: &[&dyn Suite] = &[FIRST, SECOND, THIRD, FOURTH];
static FOURTH: &Lib<{ SHORT }, { SHORT * 2 }> = &Lib { id: 4 };

fn main() {
    for s in ALL {
        let mut o = s.open();
        println!("{s:?} {:?} {} {o:?}", s.sizes(), o.step());
    }
}
