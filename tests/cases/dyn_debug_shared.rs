// `Debug` of what is shared, behind a `dyn` that requires it, as rustls' `dyn Signer`: the enum's
// `Debug` is a function with effects, and so is that of what holds one.
use std::fmt::Debug;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

trait Signer: Debug + Send + Sync {
    fn sign(&self) -> u32;
}

#[derive(Debug)]
struct Counting {
    used: Arc<AtomicU32>,
}

#[derive(Debug)]
struct Fixed;

impl Signer for Counting {
    fn sign(&self) -> u32 {
        self.used.fetch_add(1, Ordering::SeqCst) + 1
    }
}

impl Signer for Fixed {
    fn sign(&self) -> u32 {
        7
    }
}

#[derive(Debug)]
struct Config {
    name: &'static str,
    signer: Box<dyn Signer>,
}

fn main() {
    let used = Arc::new(AtomicU32::new(0));
    let c = Config { name: "a", signer: Box::new(Counting { used: used.clone() }) };
    let d = Config { name: "b", signer: Box::new(Fixed) };
    println!("{} {}", c.signer.sign(), d.signer.sign());
    println!("{c:?}");
    println!("{:?} {d:?}", c.signer);
}
