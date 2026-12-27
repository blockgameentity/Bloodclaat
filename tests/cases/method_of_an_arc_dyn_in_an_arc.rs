//! A method of an `Arc<dyn Trait>` in a struct that is itself behind an `Arc` or a `&`, as rustls asks
//! `certkey.key.choose_scheme(..)` of an `Arc<CertifiedKey>` and `config.ticketer.enabled()` of a `&ServerConfig`.
use std::fmt::Debug;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

pub trait Signer: Debug + Send + Sync {
    fn sign(&self, message: &[u8]) -> Vec<u8>;
}

pub trait SigningKey: Debug + Send + Sync {
    fn choose(&self, offered: &[u16]) -> Option<Box<dyn Signer>>;
    fn algorithm(&self) -> u8;
}

#[derive(Debug)]
pub struct Fixed(u16);

#[derive(Debug)]
pub struct Counting {
    scheme: u16,
    asked: AtomicU32,
}

#[derive(Debug)]
struct Xor(u8);

impl Signer for Xor {
    fn sign(&self, message: &[u8]) -> Vec<u8> {
        message.iter().map(|b| b ^ self.0).collect()
    }
}

impl SigningKey for Fixed {
    fn choose(&self, offered: &[u16]) -> Option<Box<dyn Signer>> {
        if offered.contains(&self.0) { Some(Box::new(Xor(self.0 as u8))) } else { None }
    }
    fn algorithm(&self) -> u8 {
        1
    }
}

impl SigningKey for Counting {
    fn choose(&self, offered: &[u16]) -> Option<Box<dyn Signer>> {
        let asked = self.asked.fetch_add(1, Ordering::Relaxed);
        if offered.contains(&self.scheme) { Some(Box::new(Xor(asked as u8))) } else { None }
    }
    fn algorithm(&self) -> u8 {
        self.asked.load(Ordering::Relaxed) as u8
    }
}

#[derive(Debug)]
pub struct Certified {
    cert: Vec<u8>,
    key: Arc<dyn SigningKey>,
}

pub trait Resolves: Debug + Send + Sync {
    fn resolve(&self, offered: &[u16]) -> Option<Arc<Certified>>;
}

#[derive(Debug)]
struct Always(Arc<Certified>);

impl Resolves for Always {
    fn resolve(&self, _offered: &[u16]) -> Option<Arc<Certified>> {
        Some(Arc::clone(&self.0))
    }
}

pub enum Details {
    Empty,
    Verify { certkey: Arc<Certified>, signer: Box<dyn Signer> },
}

impl Details {
    fn resolve(resolver: &dyn Resolves, offered: &[u16]) -> Self {
        if let Some(certkey) = resolver.resolve(offered) {
            if let Some(signer) = certkey.key.choose(offered) {
                return Self::Verify { certkey, signer };
            }
        }
        Self::Empty
    }
}

pub struct Config {
    key: Arc<dyn SigningKey>,
    resolver: Arc<dyn Resolves>,
}

fn algorithm(config: &Config) -> u8 {
    let first = config.key.algorithm();
    if first > 0 { first } else { config.key.algorithm() + 100 }
}

fn main() {
    let counting: Arc<dyn SigningKey> = Arc::new(Counting { scheme: 7, asked: AtomicU32::new(0) });
    let config = Arc::new(Config {
        key: Arc::clone(&counting),
        resolver: Arc::new(Always(Arc::new(Certified { cert: vec![1, 2], key: counting }))),
    });
    println!("{}", algorithm(&config));
    for offered in [&[7u16, 8][..], &[9], &[7]] {
        match Details::resolve(&*config.resolver, offered) {
            Details::Empty => println!("empty {}", algorithm(&config)),
            Details::Verify { certkey, signer } => println!("{:?} {:?} {}", certkey.cert, signer.sign(&[1, 2, 3]), certkey.key.algorithm()),
        }
    }
    let fixed = Config { key: Arc::new(Fixed(3)), resolver: Arc::new(Always(Arc::new(Certified { cert: vec![], key: Arc::new(Fixed(5)) }))) };
    println!("{} {}", algorithm(&fixed), matches!(Details::resolve(&*fixed.resolver, &[5]), Details::Verify { .. }));
}
