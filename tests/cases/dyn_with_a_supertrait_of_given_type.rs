//! A `dyn` of a trait whose supertrait is given a type, `trait JwtSigner: Signer<Vec<u8>>` as jsonwebtoken has it: the
//! supertrait's methods are called on it, one written and one a default, also where they need services.
use std::sync::Mutex;

trait Signer<S> {
    fn sign(&self, message: &[u8]) -> S {
        self.try_sign(message).expect("signing failed")
    }
    fn try_sign(&self, message: &[u8]) -> Result<S, String>;
}

trait Named<K, V> {
    fn named(&self, key: K) -> V;
}

trait Middle<V>: Named<u8, V> {
    fn middle(&self) -> V {
        self.named(7)
    }
}

trait JwtSigner: Signer<Vec<u8>> + Middle<String> {
    fn algorithm(&self) -> u32;
}

static COUNT: Mutex<u32> = Mutex::new(0);

struct Adding(u8);
struct Counting;

impl Signer<Vec<u8>> for Adding {
    fn try_sign(&self, message: &[u8]) -> Result<Vec<u8>, String> {
        if message.is_empty() { Err("empty".to_string()) } else { Ok(message.iter().map(|b| b + self.0).collect()) }
    }
}

impl Signer<Vec<u8>> for Counting {
    fn try_sign(&self, message: &[u8]) -> Result<Vec<u8>, String> {
        let mut count = COUNT.lock().unwrap();
        *count += 1;
        Ok(vec![*count as u8, message.len() as u8])
    }
}

/// Beside the one the `dyn` asks for.
impl Signer<u64> for Counting {
    fn try_sign(&self, message: &[u8]) -> Result<u64, String> {
        Ok(message.len() as u64)
    }
}

impl Named<u8, String> for Adding {
    fn named(&self, key: u8) -> String {
        format!("adding {key}")
    }
}

impl Named<u8, String> for Counting {
    fn named(&self, key: u8) -> String {
        format!("counting {key} {}", COUNT.lock().unwrap())
    }
}

impl Middle<String> for Adding {}
impl Middle<String> for Counting {}

impl JwtSigner for Adding {
    fn algorithm(&self) -> u32 {
        1
    }
}

impl JwtSigner for Counting {
    fn algorithm(&self) -> u32 {
        2
    }
}

fn new_signer(by: u8) -> Result<Box<dyn JwtSigner>, String> {
    match by {
        0 => Err("none".to_string()),
        9 => Ok(Box::new(Counting) as Box<dyn JwtSigner>),
        _ => Ok(Box::new(Adding(by)) as Box<dyn JwtSigner>),
    }
}

fn main() {
    let whole: u64 = Counting.sign(b"four");
    println!("{whole}");
    for by in [0, 1, 9] {
        match new_signer(by) {
            Ok(signer) => {
                println!("{} {:?} {:?}", signer.algorithm(), signer.try_sign(b"abc"), signer.sign(b"xyz"));
                println!("{} {}", signer.named(3), signer.middle());
                println!("{:?}", signer.try_sign(b""));
            }
            Err(e) => println!("{e}"),
        }
    }
}
