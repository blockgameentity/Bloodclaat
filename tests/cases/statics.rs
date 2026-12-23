//! Statics and thread-locals: tables that are constants, and state that lives on between calls.
#![allow(static_mut_refs)]
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU8, AtomicU32, AtomicU64, AtomicUsize, Ordering};

#[derive(Clone, Copy)]
struct Entry {
    key: u32,
    name: &'static str,
}

const BASE: u64 = 1 << 40;
const UNSET: u8 = u8::MAX;

static TABLE: [u32; 4] = [1, 2, 3, 4];
static ENTRIES: [Entry; 2] = [Entry { key: 7, name: "seven" }, Entry { key: 9, name: "nine" }];

static mut COUNT: u32 = 7;
static mut SIGNED: i8 = -(3 + 4);
static mut RING: [u16; 4] = [0; 4];
static mut HEAD: usize = 0;

static HITS: AtomicU64 = AtomicU64::new(BASE + 2);
static LEVEL: AtomicU8 = AtomicU8::new(UNSET);
static FLAG: AtomicBool = AtomicBool::new(!false);
static LOW: AtomicI32 = AtomicI32::new(i32::MIN + 1);
static SLOTS: [AtomicU32; 3] = [const { AtomicU32::new(5) }; 3];

thread_local! {
    static DEPTH: Cell<u32> = const { Cell::new(0) };
    static LAZY: Cell<i64> = Cell::new(3 - 10);
}

mod ids {
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT: AtomicUsize = AtomicUsize::new(100);

    pub fn next() -> usize {
        NEXT.fetch_add(1, Ordering::Relaxed)
    }
}

fn once_per_call() -> u32 {
    static CALLS: AtomicU32 = AtomicU32::new(0);
    static mut LAST: u32 = 40;
    unsafe {
        LAST += 2;
        CALLS.fetch_add(1, Ordering::SeqCst) * 1000 + LAST
    }
}

fn push(v: u16) {
    unsafe {
        RING[HEAD % 4] = v;
        HEAD += 1;
    }
}

fn step() -> u32 {
    unsafe {
        COUNT += 1;
        COUNT
    }
}

fn nest(n: u32) -> u32 {
    DEPTH.with(|d| d.set(d.get() + 1));
    let inner = if n > 0 { nest(n - 1) } else { DEPTH.get() };
    DEPTH.with(|d| d.set(d.get() - 1));
    inner
}

pub fn run() -> String {
    let mut out = String::new();
    let mut i = 0usize;
    let mut sum = 0u32;
    while i < 4 {
        sum = sum * 10 + TABLE[i];
        i += 1;
    }
    out.push_str(&format!("{} {} {}\n", sum, ENTRIES[1].key, ENTRIES[0].name));

    let a = step();
    let b = step();
    // The right side runs before the static is read.
    unsafe { COUNT += step(); }
    let c = unsafe { COUNT };
    unsafe {
        COUNT = c * 2;
        SIGNED = SIGNED.wrapping_sub(122);
    }
    out.push_str(&format!("{} {} {} {} {}\n", a, b, c, unsafe { COUNT }, unsafe { SIGNED }));

    for v in 1..7u16 {
        push(v * 3);
    }
    unsafe {
        RING[1] += RING[0];
        out.push_str(&format!("{} {} {} {} {}\n", RING[0], RING[1], RING[2], RING[3], HEAD));
    }

    let h = HITS.fetch_add(5, Ordering::SeqCst);
    let l = LEVEL.swap(3, Ordering::SeqCst);
    let f = FLAG.fetch_xor(true, Ordering::SeqCst);
    let m = LOW.fetch_sub(1, Ordering::SeqCst);
    let n = LOW.fetch_max(-4, Ordering::SeqCst);
    out.push_str(&format!("{} {} {} {} {} {}\n", h, HITS.load(Ordering::Relaxed), l, LEVEL.load(Ordering::Relaxed), f, FLAG.load(Ordering::Relaxed)));
    out.push_str(&format!("{} {} {}\n", m, n, LOW.load(Ordering::Relaxed)));

    SLOTS[1].store(8, Ordering::Release);
    let k = 2;
    SLOTS[k].fetch_add(1, Ordering::AcqRel);
    let won = matches!(SLOTS[0].compare_exchange(5, 11, Ordering::SeqCst, Ordering::SeqCst), Ok(5));
    let lost = matches!(SLOTS[0].compare_exchange(5, 12, Ordering::SeqCst, Ordering::SeqCst), Err(11));
    out.push_str(&format!("{} {} {} {} {}\n", SLOTS[0].load(Ordering::Acquire), SLOTS[1].load(Ordering::Acquire), SLOTS[k].load(Ordering::Acquire), won, lost));

    let x = ids::next();
    let y = ids::next();
    let z = once_per_call();
    let w = once_per_call();
    out.push_str(&format!("{} {} {} {}\n", x, y, z, w));

    let deep = nest(3);
    let lazy = LAZY.get();
    LAZY.set(lazy * 6);
    let old = LAZY.replace(1);
    out.push_str(&format!("{} {} {} {} {}\n", deep, DEPTH.get(), lazy, old, LAZY.with(|v| v.get())));
    out
}
