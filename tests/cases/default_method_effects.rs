// A trait method that only the trait writes, which needs services through a method each type writes,
// called on a type parameter.
use std::sync::atomic::{AtomicU64, Ordering};

static READS: AtomicU64 = AtomicU64::new(0);

trait Reader {
    fn byte(&mut self) -> u8;

    fn word(&mut self) -> u64 {
        let low = self.byte() as u64;
        low | (self.byte() as u64) << 8
    }
}

struct Counted {
    at: u8,
}

impl Reader for Counted {
    fn byte(&mut self) -> u8 {
        READS.fetch_add(1, Ordering::SeqCst);
        self.at += 1;
        self.at
    }
}

fn two<R: Reader>(r: &mut R) -> (u64, u64) {
    (r.word(), r.word())
}

pub fn run() -> String {
    let mut c = Counted { at: 0 };
    let got = two(&mut c);
    format!("{got:?} {}", READS.load(Ordering::SeqCst))
}
