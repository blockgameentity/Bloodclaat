// A trait that `&'static Algorithm` has and `Algorithm` has not, asked through a holder, as ring's keys made of what HKDF puts out.
#[derive(Debug, PartialEq)]
pub struct Algorithm {
    name: &'static str,
    len: usize,
}

pub static SHORT: Algorithm = Algorithm { name: "short", len: 3 };
pub static LONG: Algorithm = Algorithm { name: "long", len: 6 };

#[derive(Clone, Copy)]
pub struct Digest(usize);

pub trait KeyType {
    fn len(&self) -> usize;
}

impl KeyType for &'static Algorithm {
    fn len(&self) -> usize {
        self.len
    }
}

impl KeyType for Digest {
    fn len(&self) -> usize {
        self.0 * 2
    }
}

pub struct Okm<'a, L: KeyType> {
    info: &'a [u8],
    len: L,
    len_cached: usize,
}

impl<L: KeyType> Okm<'_, L> {
    pub fn len(&self) -> &L {
        &self.len
    }
    pub fn fill(self, out: &mut [u8]) -> Result<(), usize> {
        if out.len() != self.len_cached {
            return Err(self.len_cached);
        }
        for (i, b) in out.iter_mut().enumerate() {
            *b = self.info[i % self.info.len()] + i as u8;
        }
        Ok(())
    }
}

fn expand<L: KeyType>(info: &[u8], len: L) -> Okm<'_, L> {
    let len_cached = len.len();
    Okm { info, len, len_cached }
}

pub struct Key {
    algorithm: &'static Algorithm,
    bytes: Vec<u8>,
}

impl From<Okm<'_, &'static Algorithm>> for Key {
    fn from(okm: Okm<&'static Algorithm>) -> Self {
        let mut bytes = [0; 8];
        let algorithm = *okm.len();
        let bytes = &mut bytes[..algorithm.len()];
        okm.fill(bytes).unwrap();
        Self::new(algorithm, bytes)
    }
}

impl Key {
    pub fn new(algorithm: &'static Algorithm, bytes: &[u8]) -> Self {
        Key { algorithm, bytes: bytes.to_vec() }
    }
}

impl From<Okm<'_, Digest>> for Vec<u8> {
    fn from(okm: Okm<Digest>) -> Self {
        let mut bytes = vec![0; okm.len().len()];
        okm.fill(&mut bytes).unwrap();
        bytes
    }
}

pub fn run() -> String {
    let a: Key = expand(b"ab", &SHORT).into();
    let b = Key::from(expand(&[1, 2, 3], &LONG));
    let c: Vec<u8> = expand(&[9], Digest(2)).into();
    let wrong = expand(&[1], &LONG).fill(&mut [0; 2]);
    format!("{} {:?} {} {:?} {c:?} {wrong:?} {}", a.algorithm.name, a.bytes, b.algorithm.name, b.bytes, *a.algorithm == SHORT)
}
