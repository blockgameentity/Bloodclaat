//! A `Result` whose error has no value: `match` and `let` need no arm for it, here and in what a trait's
//! blanket implementation makes of a type's own error.
use std::convert::Infallible;

pub trait TryRng {
    type Error: std::fmt::Debug;
    fn try_next(&mut self) -> Result<u32, Self::Error>;
}

pub trait Rng: TryRng<Error = Infallible> {
    fn next(&mut self) -> u32;
    fn twice(&mut self) -> u64;
}

impl<R: TryRng<Error = Infallible> + ?Sized> Rng for R {
    fn next(&mut self) -> u32 {
        match self.try_next() {
            Ok(x) => x,
        }
    }
    fn twice(&mut self) -> u64 {
        let Ok(x) = self.try_next();
        x as u64 * 2
    }
}

pub struct Steps(u32);

impl TryRng for Steps {
    type Error = Infallible;
    fn try_next(&mut self) -> Result<u32, Infallible> {
        self.0 += 3;
        Ok(self.0)
    }
}

pub struct Other(u32);

impl TryRng for Other {
    type Error = Infallible;
    fn try_next(&mut self) -> Result<u32, Infallible> {
        self.0 *= 2;
        Ok(self.0)
    }
}

enum Nothing {}

fn sure(n: Option<u8>) -> Result<Option<u8>, Nothing> {
    Ok(n)
}

fn told(n: Option<u8>) -> u8 {
    match sure(n) {
        Ok(Some(x)) if x > 9 => 9,
        Ok(Some(x)) => x,
        Ok(None) => 0,
    }
}

pub fn run() -> String {
    let (mut s, mut o) = (Steps(1), Other(5));
    format!("{} {} {} {} {} {} {}", s.next(), s.twice(), o.next(), o.twice(), told(Some(4)), told(Some(12)), told(None))
}
