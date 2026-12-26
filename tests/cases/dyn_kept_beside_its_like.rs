// A `&dyn Random` kept in a struct that is a `Random` itself, as ring's NonceRandom.
pub trait Random: sealed::Random {
    fn fill(&self, out: &mut [u8]) -> Result<(), u8>;
}

impl<T: sealed::Random> Random for T {
    fn fill(&self, out: &mut [u8]) -> Result<(), u8> {
        self.fill_impl(out)
    }
}

mod sealed {
    pub trait Random: core::fmt::Debug {
        fn fill_impl(&self, out: &mut [u8]) -> Result<(), u8>;
    }
}

#[derive(Debug)]
pub struct Steps(u8);

impl sealed::Random for Steps {
    fn fill_impl(&self, out: &mut [u8]) -> Result<(), u8> {
        for (i, b) in out.iter_mut().enumerate() {
            *b = self.0 + i as u8;
        }
        if out.is_empty() { Err(self.0) } else { Ok(()) }
    }
}

pub struct Key(Vec<u8>);

struct Nonce<'a> {
    key: &'a Key,
    message: &'a [u8],
    rng: &'a dyn Random,
}

impl core::fmt::Debug for Nonce<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Nonce").finish()
    }
}

impl sealed::Random for Nonce<'_> {
    fn fill_impl(&self, out: &mut [u8]) -> Result<(), u8> {
        self.rng.fill(out)?;
        for (i, b) in out.iter_mut().enumerate() {
            *b ^= self.key.0[i % self.key.0.len()] + self.message.len() as u8;
        }
        Ok(())
    }
}

pub struct Pair {
    key: Key,
}

impl Pair {
    pub fn sign(&self, rng: &dyn Random, message: &[u8]) -> Result<Vec<u8>, u8> {
        let nonce = Nonce { key: &self.key, message, rng };
        self.digest(message.len(), &nonce)
    }

    fn digest(&self, n: usize, rng: &dyn Random) -> Result<Vec<u8>, u8> {
        let mut out = vec![0; n];
        rng.fill(&mut out)?;
        out.push(self.key.0[0]);
        Ok(out)
    }
}

pub fn run() -> String {
    let pair = Pair { key: Key(vec![7, 9]) };
    format!("{:?} {:?}", pair.sign(&Steps(3), b"abc"), pair.sign(&Steps(8), b""))
}
