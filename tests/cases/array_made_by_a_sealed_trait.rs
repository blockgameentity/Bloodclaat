// A trait for arrays of any length, called through a second trait that every such type has.
mod sealed {
    pub trait Makes: Sized {
        fn zero() -> Self;
        fn as_mut_bytes(&mut self) -> &mut [u8];
    }

    impl<const N: usize> Makes for [u8; N] {
        fn zero() -> Self { [0; N] }
        fn as_mut_bytes(&mut self) -> &mut [u8] { &mut self[..] }
    }
}

pub trait Makes: sealed::Makes {}
impl<T> Makes for T where T: sealed::Makes {}

pub struct Random<T: Makes>(T);

impl<T: Makes> Random<T> {
    pub fn expose(self) -> T { self.0 }
}

trait Source {
    fn fill(&self, to: &mut [u8]) -> Result<(), String>;
}

struct Steps(u8);

impl Source for Steps {
    fn fill(&self, to: &mut [u8]) -> Result<(), String> {
        if to.len() > 40 { return Err(format!("{} is too long", to.len())); }
        for (i, b) in to.iter_mut().enumerate() { *b = self.0.wrapping_mul(i as u8 + 1); }
        Ok(())
    }
}

fn generate<T: Makes>(from: &dyn Source) -> Result<Random<T>, String> {
    let mut r = T::zero();
    from.fill(r.as_mut_bytes())?;
    Ok(Random(r))
}

fn seeded(from: &dyn Source) -> Result<Vec<u8>, String> {
    let seed: [u8; 32] = generate(from)?.expose();
    let few: [u8; 4] = generate(from)?.expose();
    Ok(seed[28..].iter().chain(few.iter()).copied().collect())
}

fn main() {
    println!("{:?}", seeded(&Steps(3)));
    println!("{:?}", seeded(&Steps(9)));
    println!("{:?}", generate::<[u8; 41]>(&Steps(1)).map(|r| r.expose().len()));
}
