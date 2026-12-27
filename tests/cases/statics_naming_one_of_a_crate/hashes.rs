//! A constant that keeps a function which calls C.
unsafe extern "C" { fn toupper(c: i32) -> i32; }

pub struct Hash {
    pub len: usize,
    run: fn(&[u8]) -> u32,
}

impl Hash {
    pub fn of(&self, m: &[u8]) -> u32 { (self.run)(m) }
}

fn upper_sum(m: &[u8]) -> u32 { m.iter().map(|b| unsafe { toupper(*b as i32) } as u32).sum() }

pub static UPPER: Hash = Hash { len: 4, run: upper_sum };

pub struct Params(pub &'static Hash, pub u32);

impl Params {
    pub(crate) const fn new(h: &'static Hash, least: u32) -> Params { Params(h, least) }
    pub fn check(&self, m: &[u8]) -> bool { m.len() as u32 >= self.1 && self.0.of(m) % 2 == 1 }
}

pub const LONG: Params = Params::new(&UPPER, 2);
