//! Atomics and `Cell`: state that changes through a shared reference.
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU8, AtomicU64, AtomicUsize, Ordering, fence};

struct Counters {
    hits: AtomicU64,
    low: AtomicU8,
    signed: AtomicI32,
    on: AtomicBool,
    last: Cell<u32>,
    seen: Cell<Option<u32>>,
}

fn touch(c: &Counters, by: u32) -> u64 {
    let before = c.hits.fetch_add(by as u64, Ordering::Relaxed);
    c.last.set(c.last.get().wrapping_add(by));
    c.on.store(!c.on.load(Ordering::Acquire), Ordering::Release);
    before
}

fn bump(n: &AtomicUsize) -> usize {
    n.fetch_add(1, Ordering::SeqCst)
}

pub fn run() -> String {
    let mut out = String::new();
    let c = Counters {
        hits: AtomicU64::new(40),
        low: AtomicU8::new(250),
        signed: AtomicI32::new(-5),
        on: AtomicBool::new(false),
        last: Cell::new(u32::MAX),
        seen: Cell::new(None),
    };
    let a = touch(&c, 3);
    let b = touch(&c, 4);
    out.push_str(&format!("{} {} {} {}\n", a, b, c.hits.load(Ordering::SeqCst), c.last.get()));
    let w = c.low.fetch_add(10, Ordering::Relaxed);
    let x = c.low.fetch_sub(5, Ordering::Relaxed);
    let y = c.low.fetch_and(0x0f, Ordering::Relaxed);
    let z = c.low.fetch_or(0x30, Ordering::Relaxed);
    let v = c.low.fetch_xor(0xff, Ordering::Relaxed);
    let u = c.low.fetch_nand(0x0f, Ordering::Relaxed);
    out.push_str(&format!("{} {} {} {} {} {} {}\n", w, x, y, z, v, u, c.low.load(Ordering::Relaxed)));
    let m = c.signed.fetch_max(2, Ordering::AcqRel);
    let n = c.signed.fetch_min(-9, Ordering::AcqRel);
    let s = c.signed.swap(7, Ordering::SeqCst);
    fence(Ordering::SeqCst);
    out.push_str(&format!("{} {} {} {}\n", m, n, s, c.signed.load(Ordering::Relaxed)));
    let first = match c.signed.compare_exchange(7, 8, Ordering::SeqCst, Ordering::Relaxed) {
        Ok(old) => old,
        Err(now) => now + 100,
    };
    let second = match c.signed.compare_exchange_weak(7, 9, Ordering::SeqCst, Ordering::Relaxed) {
        Ok(old) => old,
        Err(now) => now + 100,
    };
    let third = match c.signed.fetch_update(Ordering::SeqCst, Ordering::Relaxed, |old| if old > 0 { Some(old * 2) } else { None }) {
        Ok(old) => old,
        Err(now) => now + 100,
    };
    out.push_str(&format!("{} {} {} {}\n", first, second, third, c.signed.load(Ordering::Relaxed)));
    let old = c.last.replace(9);
    c.seen.set(Some(old));
    let got = match c.seen.get() {
        Some(v) => v,
        None => 0,
    };
    out.push_str(&format!("{} {} {}\n", old, c.last.get(), got));
    let n = AtomicUsize::new(0);
    let p = bump(&n);
    let q = bump(&n);
    out.push_str(&format!("{} {} {} {}\n", p, q, n.into_inner(), c.on.load(Ordering::Relaxed)));
    let gate = AtomicBool::new(true);
    let g = gate.fetch_and(false, Ordering::SeqCst);
    let h = gate.fetch_or(true, Ordering::SeqCst);
    let i = gate.swap(false, Ordering::SeqCst);
    out.push_str(&format!("{} {} {}\n", g, h, i));
    let waited = AtomicUsize::new(0);
    while waited.load(Ordering::Acquire) < 3 {
        waited.fetch_add(1, Ordering::AcqRel);
        #[allow(deprecated)]
        std::sync::atomic::spin_loop_hint();
        std::hint::spin_loop();
        std::sync::atomic::compiler_fence(Ordering::SeqCst);
    }
    out.push_str(&format!("{}\n", std::hint::black_box(waited.into_inner())));
    out
}
