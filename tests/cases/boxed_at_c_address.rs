//! A struct of numbers, pointers and atomics, boxed and made raw: one place in memory that
//! references and pointers to it all name, and that threads share.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::thread;

#[repr(C)]
struct Counted {
    table: *const u8,
    bits: u32,
    refs: AtomicU32,
    total: AtomicU64,
}

impl Counted {
    fn new(bits: u32) -> *mut Counted {
        Box::into_raw(Box::new(Counted { table: std::ptr::null(), bits, refs: AtomicU32::new(1), total: AtomicU64::new(0) }))
    }

    fn add(&self, n: u64) {
        self.total.fetch_add(n, Ordering::SeqCst);
    }
}

fn add_ref(this: *const Counted) -> u32 {
    // SAFETY: the object lives.
    unsafe { &*this }.refs.fetch_add(1, Ordering::Relaxed) + 1
}

fn release(this: *mut Counted) -> u32 {
    // SAFETY: the object lives.
    let left = unsafe { &*this }.refs.fetch_sub(1, Ordering::AcqRel) - 1;
    if left == 0 {
        // SAFETY: that was the last reference to the box.
        drop(unsafe { Box::from_raw(this) });
    }
    left
}

fn set_bits(this: *mut Counted, to: u32) {
    // SAFETY: nothing else uses the object.
    let object = unsafe { &mut *this };
    object.bits = to;
    object.bits += 1;
}

fn main() {
    let this = Counted::new(3);
    set_bits(this, 40);
    let at = this as usize;
    let threads: Vec<_> = (0..4)
        .map(|k| {
            thread::spawn(move || {
                let this = at as *mut Counted;
                for _ in 0..1000 {
                    add_ref(this);
                    // SAFETY: a reference is held.
                    unsafe { (*this).add(k) };
                    release(this);
                }
            })
        })
        .collect();
    for t in threads {
        t.join().unwrap();
    }
    // SAFETY: the first reference is still held.
    let (bits, total, table) = unsafe { ((*this).bits, (*this).total.load(Ordering::SeqCst), (*this).table) };
    println!("{bits} {total} {} {}", table.is_null(), add_ref(this));
    println!("{} {}", release(this), release(this));
}
