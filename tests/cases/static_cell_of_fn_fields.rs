//! A struct of `fn` fields behind a `static` cell, made from what is chosen or from closures that only panic, as
//! jsonwebtoken's `CryptoProvider`: the cell keeps no `fn` value, so each field is a number there.
use std::sync::OnceLock;

type Answer<T> = Result<T, String>;

trait Sign<S> {
    fn sign(&self, message: &[u8]) -> Answer<S>;
}

trait Signer: Sign<Vec<u8>> {
    fn algorithm(&self) -> u8;
}

struct Adding(u8);

impl Signer for Adding {
    fn algorithm(&self) -> u8 {
        self.0
    }
}

impl Sign<Vec<u8>> for Adding {
    fn sign(&self, message: &[u8]) -> Answer<Vec<u8>> {
        Ok(message.iter().map(|b| b.wrapping_add(self.0)).collect())
    }
}

struct Provider {
    signer: fn(&u8, &str) -> Answer<Box<dyn Signer>>,
    parts: Parts,
}

struct Parts {
    split: fn(&[u8]) -> Answer<(Vec<u8>, Vec<u8>)>,
    digest: fn(&[u8], u8) -> Vec<u8>,
}

impl Parts {
    const fn unimplemented() -> Self {
        const WHY: &str = "no provider";
        Self { split: |_| panic!("{}", WHY), digest: |_, _| panic!("{}", WHY) }
    }
}

fn new_signer(by: &u8, key: &str) -> Answer<Box<dyn Signer>> {
    if key.is_empty() { Err("no key".to_string()) } else { Ok(Box::new(Adding(*by))) }
}

fn split(all: &[u8]) -> Answer<(Vec<u8>, Vec<u8>)> {
    let (a, b) = all.split_at(all.len() / 2);
    Ok((a.to_vec(), b.to_vec()))
}

fn digest(all: &[u8], start: u8) -> Vec<u8> {
    vec![all.iter().fold(start, |a, b| a ^ b)]
}

static CHOSEN: Provider = Provider { signer: new_signer, parts: Parts { split, digest } };
static DEFAULT: OnceLock<&'static Provider> = OnceLock::new();

impl Provider {
    fn install(&'static self) -> bool {
        DEFAULT.set(self).is_ok()
    }

    fn get() -> &'static Self {
        DEFAULT.get_or_init(Provider::from_features)
    }

    fn from_features() -> &'static Self {
        if std::env::args().count() < 100 {
            return &CHOSEN;
        }
        const WHY: &str = "not installed";
        static INSTANCE: Provider = Provider { signer: |_, _| panic!("{}", WHY), parts: Parts::unimplemented() };
        &INSTANCE
    }
}

fn sign(by: u8, key: &str, message: &[u8]) -> Answer<Vec<u8>> {
    let signer = (Provider::get().signer)(&by, key)?;
    if signer.algorithm() == 9 { return Err("no such algorithm".to_string()) }
    signer.sign(message)
}

fn main() {
    println!("{:?} {:?}", sign(1, "k", b"abc"), sign(1, "", b"abc"));
    println!("{:?}", (Provider::get().parts.split)(b"abcd"));
    println!("{:?}", (Provider::get().parts.digest)(b"abcd", 7));
    println!("{}", CHOSEN.install());
}
