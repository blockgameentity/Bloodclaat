// A default method that asks another trait of `Self` and names that one's type, in a trait with a type of
// its own: rand_core's SeedableRng::try_fork.
#[derive(Debug, PartialEq)]
pub struct Dry(u32);

pub trait TryNext {
    type Error;
    fn try_next(&mut self) -> Result<u32, Self::Error>;
}

pub trait Seeded: Sized {
    type Seed;
    fn from_seed(seed: Self::Seed) -> Self;
    fn from_number(n: u32) -> Self;
    fn try_fork(&mut self) -> Result<Self, Self::Error>
    where
        Self: TryNext,
    {
        let n = self.try_next()?;
        Ok(Self::from_number(n))
    }
}

#[derive(Debug)]
pub struct Counter {
    at: u32,
}

impl TryNext for Counter {
    type Error = Dry;
    fn try_next(&mut self) -> Result<u32, Dry> {
        self.at += 3;
        if self.at > 10 { Err(Dry(self.at)) } else { Ok(self.at * 2) }
    }
}

impl Seeded for Counter {
    type Seed = [u8; 2];
    fn from_seed(seed: [u8; 2]) -> Self {
        Counter { at: seed[0] as u32 + seed[1] as u32 }
    }
    fn from_number(n: u32) -> Self {
        Counter { at: n }
    }
}

pub struct Plain(u32);

impl Seeded for Plain {
    type Seed = u32;
    fn from_seed(seed: u32) -> Self {
        Plain(seed)
    }
    fn from_number(n: u32) -> Self {
        Plain(n + 1)
    }
}

pub fn run() -> String {
    let mut c = Counter::from_seed([1, 2]);
    let first = c.try_fork();
    let second = c.try_fork().unwrap().try_fork().map(|c| c.at);
    format!("{:?} {:?} {:?} {}", first, second, c, Plain::from_number(Plain::from_seed(4).0).0)
}
