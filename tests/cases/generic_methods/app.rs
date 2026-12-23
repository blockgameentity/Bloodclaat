//! Calls generic trait methods on receivers of known types.

use base::{Heavy, Light, Scale, Weigh};

struct Fruit(u32);

impl Scale for Fruit {
    fn base(&self) -> u32 {
        self.0
    }
    fn measure<W: Weigh>(&self, extra: u32) -> u64 {
        W::weight(self.0 + extra)
    }
}

struct Stone(Vec<u32>);

impl Stone {
    /// Has the name of the trait's default.
    fn twice(&self) -> u32 {
        77
    }
}

impl Scale for Stone {
    fn base(&self) -> u32 {
        self.0.len() as u32
    }
    fn measure<W: Weigh>(&self, extra: u32) -> u64 {
        self.0.iter().map(|x| W::weight(*x)).sum::<u64>() + W::weight(extra)
    }
}

pub fn run() -> String {
    let mut f = Fruit(3);
    let mut s = Stone(vec![5, 6]);
    let a = f.measure::<Light>(1);
    let b = f.measure::<Heavy>(2);
    let c = s.measure::<Heavy>(3);
    let d = f.twice::<Light>();
    let e = Scale::twice::<Heavy>(&mut s);
    format!("{a} {b} {c} {d} {e} {}\n", s.twice())
}
