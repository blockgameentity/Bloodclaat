// A type whose own `update` stands beside the generic one a blanket gives it, as sha2's and digest's.
use std::sync::atomic::{AtomicUsize, Ordering};

static CALLS: AtomicUsize = AtomicUsize::new(0);

trait Update {
    fn update(&mut self, data: &[u8]);
}

trait Digest: Sized {
    fn new() -> Self;
    fn update(&mut self, data: impl AsRef<[u8]>);
    fn finish(self) -> u32;
    fn digest(data: impl AsRef<[u8]>) -> u32;
}

trait Finish {
    fn sum(self) -> u32;
}

impl<D: Update + Finish + Default> Digest for D {
    fn new() -> Self {
        D::default()
    }
    fn update(&mut self, data: impl AsRef<[u8]>) {
        Update::update(self, data.as_ref());
    }
    fn finish(self) -> u32 {
        self.sum()
    }
    fn digest(data: impl AsRef<[u8]>) -> u32 {
        let mut d = D::default();
        Update::update(&mut d, data.as_ref());
        d.sum()
    }
}

#[derive(Default)]
struct Sum(u32);

impl Update for Sum {
    fn update(&mut self, data: &[u8]) {
        CALLS.fetch_add(1, Ordering::Relaxed);
        for b in data {
            self.0 = self.0.wrapping_mul(31).wrapping_add(*b as u32);
        }
    }
}

impl Finish for Sum {
    fn sum(self) -> u32 {
        self.0
    }
}

fn main() {
    let mut s = Sum::new();
    Digest::update(&mut s, "ab");
    Digest::update(&mut s, [99u8]);
    println!("{}", s.finish());
    println!("{}", Sum::digest(b"abc"));
    println!("{} calls", CALLS.load(Ordering::Relaxed));
}
