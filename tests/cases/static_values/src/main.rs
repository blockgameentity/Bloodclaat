use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};

static HITS: AtomicU64 = AtomicU64::new(0);
static MISSES: AtomicU64 = AtomicU64::new(0);
static CACHED: AtomicU64 = AtomicU64::new(0);
static TRANSLATED: AtomicU64 = AtomicU64::new(0);
static STALE: AtomicU32 = AtomicU32::new(5);

enum Kind {
    Content,
    Other,
}

fn counts(out: &mut Vec<(String, u64)>) {
    for (n, v) in [("hits", &HITS), ("misses", &MISSES)] {
        out.push((format!("x.{n}"), v.load(Relaxed)));
    }
}

fn bump(i: usize, hit: bool, kind: Kind) {
    [&HITS, &MISSES][i].fetch_add(1, Relaxed);
    let c = if hit { &CACHED } else { &TRANSLATED };
    c.fetch_add(2, Relaxed);
    let k = match kind {
        Kind::Content => &MISSES,
        Kind::Other => &HITS,
    };
    k.fetch_add(10, Relaxed);
}

fn read(want: bool) -> u32 {
    let c = if want { Some(&STALE) } else { None };
    match c {
        Some(c) => c.fetch_add(1, Relaxed),
        None => 0,
    }
}

fn mapped() -> [u64; 2] {
    [&HITS, &MISSES].map(|c| c.load(Relaxed))
}

fn main() {
    bump(0, true, Kind::Content);
    bump(1, false, Kind::Other);
    std::thread::spawn(|| bump(1, true, Kind::Content)).join().unwrap();
    let mut out = Vec::new();
    counts(&mut out);
    println!("{out:?}");
    println!("{:?}", mapped());
    println!("{} {}", CACHED.load(Relaxed), TRANSLATED.load(Relaxed));
    println!("{} {}", read(true), read(false));
    let get = |c: &AtomicU64| c.load(Relaxed);
    println!("{} {}", get(&HITS), get(&MISSES));
    println!("{}", STALE.load(Relaxed));
}
