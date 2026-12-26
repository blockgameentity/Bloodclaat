use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::OnceLock;

static SEEN: OnceLock<Box<[AtomicU64]>> = OnceLock::new();
static BITS: OnceLock<Box<[AtomicU32]>> = OnceLock::new();

fn seen() -> &'static [AtomicU64] {
    SEEN.get_or_init(|| (0..4).map(|_| AtomicU64::new(0)).collect())
}

fn mark(at: usize, v: u64) {
    seen()[at].fetch_add(v, Ordering::Relaxed);
}

fn note(at: usize, bit: u32) {
    let bits = BITS.get_or_init(|| (0..3).map(|i| AtomicU32::new(i)).collect());
    if bits[at].load(Ordering::Relaxed) & bit == 0 {
        bits[at].fetch_or(bit, Ordering::Relaxed);
    }
}

fn read(bits: &[AtomicU32]) -> Vec<u32> {
    bits.iter().map(|b| b.load(Ordering::Relaxed)).collect()
}

fn main() {
    mark(1, 5);
    mark(1, 2);
    mark(3, 9);
    std::thread::spawn(|| mark(0, 4)).join().unwrap();
    let all = seen();
    println!("{} {}", all.len(), all[1].load(Ordering::Relaxed));
    for (i, c) in all.iter().enumerate() {
        println!("{i}: {}", c.load(Ordering::Relaxed));
    }
    if let Some(c) = all.get(2) {
        c.store(7, Ordering::Relaxed);
    }
    println!("{:?}", all);
    println!("{}", BITS.get().is_none());
    note(2, 8);
    note(0, 1);
    if let Some(bits) = BITS.get() {
        println!("{:?}", read(bits));
    }
    hist();
    sets();
    tally(2);
    walk();
    rebound(1);
    rebound(9);
    for _ in 0..3 {
        owned();
    }
    println!("{}", all[7].load(Ordering::Relaxed));
}

struct Hist {
    buckets: Vec<AtomicU64>,
    count: AtomicU64,
}

struct Set([AtomicU64; 4]);

impl Hist {
    fn new() -> Hist {
        Hist { buckets: (0..3).map(|_| AtomicU64::new(0)).collect(), count: AtomicU64::new(0) }
    }

    fn note(&self, at: usize) {
        self.buckets[at].fetch_add(1, Ordering::Relaxed);
        self.count.fetch_add(1, Ordering::Relaxed);
    }

    fn merge_into(&self, into: &mut Vec<u64>) {
        for (i, b) in self.buckets.iter().enumerate() {
            into[i] += b.load(Ordering::Relaxed);
        }
        into[0] += self.count.load(Ordering::Relaxed);
    }
}

fn sets() {
    let t: Box<[Set]> = (0..2).map(|_| Set([const { AtomicU64::new(0) }; 4])).collect();
    let way = t[0].0[0].load(Ordering::Relaxed) as usize;
    let e = &t[way].0;
    for (dst, x) in e.iter().zip([1u64, 2, 3, 4]) {
        dst.store(x, Ordering::Relaxed);
    }
    println!("{}", e[3].load(Ordering::Relaxed));
}

fn hist() {
    let h = Hist::new();
    h.note(2);
    h.note(1);
    h.note(2);
    let mut into = vec![0; 3];
    h.merge_into(&mut into);
    println!("{into:?}");
}

/// A list of one call: it ends with the call.
pub fn owned() {
    let sizes: Vec<AtomicU64> = (0..3).map(|_| AtomicU64::new(1)).collect();
    sizes[2].fetch_add(9, Ordering::Relaxed);
    let words: Vec<AtomicU32> = (0..3).map(|i| AtomicU32::new(i + 4)).collect();
    let pairs: Vec<u64> = [7u64, 8, 9].iter().zip(&sizes).map(|(a, b)| a + b.load(Ordering::Relaxed)).collect();
    let taken: Vec<u64> = ["a", "b", "c"].iter().zip(sizes).map(|(_, b)| b.into_inner()).collect();
    let kept: &'static [AtomicU32] = words.leak();
    kept[1].fetch_add(1, Ordering::Relaxed);
    println!("{pairs:?} {taken:?} {kept:?}");
}

static TALLY: [AtomicU64; 3] = [const { AtomicU64::new(1) }; 3];

/// A static array beside lists: it stays where it is, however it is read.
pub fn tally(at: usize) {
    TALLY[at].fetch_add(1, Ordering::Relaxed);
    let all: Vec<u64> = TALLY.iter().map(|c| c.load(Ordering::Relaxed)).collect();
    let sum: u64 = TALLY.iter().map(|c| c.load(Ordering::Relaxed)).sum();
    println!("{all:?} {sum} {}", TALLY[at].load(Ordering::Relaxed));
}

/// Threads that walk a list and count in locals of the function that made it.
pub fn walk() {
    let next = AtomicU32::new(0);
    let sizes: Vec<AtomicU64> = (0..4).map(|_| AtomicU64::new(0)).collect();
    std::thread::scope(|s| {
        for _ in 0..2 {
            s.spawn(|| loop {
                let at = next.fetch_add(1, Ordering::Relaxed) as usize;
                if at >= sizes.len() {
                    break;
                }
                sizes[at].store(at as u64 + 1, Ordering::Relaxed);
            });
        }
    });
    println!("{sizes:?}");
}

static REBINDS: AtomicU64 = AtomicU64::new(0);

/// A single static counted in the body that reads a list, by name and as a kept reference.
pub fn rebound(at: usize) {
    let then = seen().get(at).map_or(0, |c| c.load(Ordering::Relaxed));
    if then != 0 {
        REBINDS.fetch_add(then, Ordering::Relaxed);
    }
    for (name, c) in [("rebinds", &REBINDS), ("first", &seen()[0])] {
        c.fetch_add(1, Ordering::Relaxed);
        println!("{name} {}", c.load(Ordering::Relaxed));
    }
    println!("{} {}", REBINDS.load(Ordering::Relaxed), seen()[0].load(Ordering::Relaxed));
}
