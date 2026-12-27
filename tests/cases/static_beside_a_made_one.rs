// Statics that name one that keeps a function, some beside what a `const fn` makes of bytes.
use std::fmt::Debug;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Id(&'static [u8]);

impl Id {
    const fn from_slice(bytes: &'static [u8]) -> Id { Id(bytes) }
}

const PLAIN: Id = Id::from_slice(b"\x01\x02");

trait Verify: Debug + Sync {
    fn verify(&self, m: &[u8]) -> bool;
}

struct Params {
    check: fn(&[u8]) -> bool,
    least: u32,
}

impl Debug for Params {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "Params({})", self.least) }
}

impl Verify for Params {
    fn verify(&self, m: &[u8]) -> bool { (self.check)(m) && m.len() as u32 >= self.least }
}

fn odd(m: &[u8]) -> bool { m.iter().map(|b| *b as u32).sum::<u32>() % 2 == 1 }

static ODD: Params = Params { check: odd, least: 2 };

trait Algorithm: Debug + Sync {
    fn id(&self) -> Id;
    fn run(&self, m: &[u8]) -> bool;
}

#[derive(Debug)]
struct Whole {
    key: Id,
    sign: Id,
    by: &'static dyn Verify,
}

impl Algorithm for Whole {
    fn id(&self) -> Id { self.sign }
    fn run(&self, m: &[u8]) -> bool { !self.key.0.is_empty() && self.by.verify(m) }
}

static NAMED: &dyn Algorithm = &Whole { key: PLAIN, sign: PLAIN, by: &ODD };

static ABSENT: &dyn Algorithm = &Whole { key: PLAIN, sign: Id::from_slice(b"\x06\t*"), by: &ODD };

fn main() {
    for a in [NAMED, ABSENT] {
        println!("{:?} {} {} {:?}", a.id(), a.run(&[1, 2]), a.run(&[1]), a);
    }
}
