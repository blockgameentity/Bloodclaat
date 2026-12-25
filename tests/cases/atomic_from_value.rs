//! An atomic made by `From` or `into` of its value, which is what `new` makes: alone, as a field
//! written in place and in a struct that an `Arc` shares.
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::sync::Arc;

struct Counted {
    refs: AtomicU32,
    saved: AtomicUsize,
}

struct Shared {
    hits: AtomicU32,
    done: AtomicBool,
}

fn made(n: usize) -> Counted {
    Counted {
        refs: 1.into(),
        saved: n.into(),
    }
}

fn main() {
    let c = made(7);
    c.refs.fetch_add(2, Ordering::SeqCst);
    println!("{} {}", c.refs.load(Ordering::SeqCst), c.saved.load(Ordering::SeqCst));
    let s = Arc::new(Shared {
        hits: AtomicU32::from(40),
        done: AtomicBool::from(true),
    });
    let t = s.clone();
    t.hits.fetch_add(2, Ordering::SeqCst);
    println!("{} {}", s.hits.load(Ordering::SeqCst), s.done.load(Ordering::SeqCst));
    let local: AtomicU32 = AtomicU32::from(9u32);
    local.store(local.load(Ordering::Relaxed) + 1, Ordering::Relaxed);
    println!("{}", local.into_inner());
}
