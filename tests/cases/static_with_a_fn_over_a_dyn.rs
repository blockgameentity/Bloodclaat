// Statics whose structs have a `fn` that takes a `&dyn` whose methods need services, as ring's CURVE25519 with its
// `generate_private_key: fn(&dyn SecureRandom, &mut [u8], Features)`, beside others that need none, and a generic `fn` type
// that could be the same one going by its parameters.
use std::io::Read;
use std::sync::{Arc, OnceLock};

#[derive(Debug)]
pub struct Unspecified;

#[derive(Clone, Copy)]
pub struct Features(u32);

pub trait SecureRandom: sealed::SecureRandom {
    fn fill(&self, dest: &mut [u8]) -> Result<(), Unspecified>;
}

impl<T> SecureRandom for T
where
    T: sealed::SecureRandom,
{
    fn fill(&self, dest: &mut [u8]) -> Result<(), Unspecified> {
        self.fill_impl(dest)
    }
}

mod sealed {
    use super::Unspecified;
    pub trait SecureRandom: core::fmt::Debug {
        fn fill_impl(&self, dest: &mut [u8]) -> Result<(), Unspecified>;
    }
}

#[derive(Debug)]
pub struct System;

impl sealed::SecureRandom for System {
    fn fill_impl(&self, dest: &mut [u8]) -> Result<(), Unspecified> {
        std::fs::File::open("/dev/zero").and_then(|mut f| f.read_exact(dest)).map_err(|_| Unspecified)
    }
}

pub struct Curve {
    pub seed_len: usize,
    check: fn(bytes: &[u8], cpu: Features) -> Result<(), Unspecified>,
    generate: fn(rng: &dyn SecureRandom, &mut [u8], cpu: Features) -> Result<(), Unspecified>,
}

pub struct Algorithm {
    curve: &'static Curve,
    valid: fn(point: &[u8]) -> bool,
    agree: fn(out: &mut [u8], mine: &[u8], cpu: Features) -> Result<(), Unspecified>,
}

static SMALL: Curve = Curve { seed_len: 4, check: small_check, generate: small_generate };
pub static AGREE: Algorithm = Algorithm { curve: &SMALL, valid: |point| point.len() == 4, agree: small_agree };

fn small_check(bytes: &[u8], _: Features) -> Result<(), Unspecified> {
    if bytes.len() == 4 { Ok(()) } else { Err(Unspecified) }
}

fn small_generate(rng: &dyn SecureRandom, out: &mut [u8], _: Features) -> Result<(), Unspecified> {
    rng.fill(out)?;
    out[0] |= 64;
    Ok(())
}

fn small_agree(out: &mut [u8], mine: &[u8], cpu: Features) -> Result<(), Unspecified> {
    for (o, m) in out.iter_mut().zip(mine) {
        *o = m + cpu.0 as u8;
    }
    Ok(())
}

trait Group: Sync {
    fn start(&self) -> Result<Vec<u8>, Unspecified>;
}

struct KxGroup {
    algorithm: &'static Algorithm,
}

impl Group for KxGroup {
    fn start(&self) -> Result<Vec<u8>, Unspecified> {
        let cpu = Features(3);
        let mut seed = [9u8; 4];
        let curve = self.algorithm.curve;
        (curve.generate)(&System, &mut seed[..curve.seed_len], cpu)?;
        (curve.check)(&seed, cpu)?;
        if !(self.algorithm.valid)(&seed) {
            return Err(Unspecified);
        }
        let mut out = [0u8; 4];
        (self.algorithm.agree)(&mut out, &seed, cpu)?;
        Ok(out.to_vec())
    }
}

static GROUP: &dyn Group = &KxGroup { algorithm: &AGREE };

struct Provider {
    groups: Vec<&'static dyn Group>,
}

static PROVIDER: OnceLock<Arc<Provider>> = OnceLock::new();

struct Shown<T> {
    of: T,
    long: fn(&T) -> bool,
}

impl<T> Shown<T> {
    fn long(&self) -> bool {
        (self.long)(&self.of)
    }
}

struct Step<T> {
    over: T,
    run: fn(&T, &mut [u8], Features) -> Result<(), Unspecified>,
}

impl<T> Step<T> {
    fn go(&self, out: &mut [u8]) -> bool {
        (self.run)(&self.over, out, Features(1)).is_ok()
    }
}

fn fill_with(n: &u8, out: &mut [u8], _: Features) -> Result<(), Unspecified> {
    out.fill(*n);
    Ok(())
}

fn main() {
    let mut three = [0u8; 3];
    println!("{}", Shown { of: 7u8, long: |n: &u8| *n > 6 }.long());
    println!("{} {:?}", Step { over: 7u8, run: fill_with }.go(&mut three), three);
    let provider = PROVIDER.get_or_init(|| Arc::new(Provider { groups: vec![GROUP] }));
    for g in &provider.groups {
        println!("{:?}", g.start());
    }
    println!("{:?}", (SMALL.check)(&[1, 2], Features(0)).is_err());
}
