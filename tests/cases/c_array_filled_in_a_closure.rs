// An array of the program that C fills through a `&mut` to it, in the closure that makes a value once,
// and a static of C that an atomic of Rust stands for: both as ring finds out what the processor can do.
use std::sync::OnceLock;
use std::sync::atomic::{AtomicI32, Ordering};

static FEATURES: OnceLock<u32> = OnceLock::new();

fn note(first: u32) -> u32 {
    if first > 1 {
        unsafe extern "C" {
            static opterr: AtomicI32;
        }
        let flag = unsafe { &opterr };
        flag.store(first as i32, Ordering::Relaxed);
    }
    first + 1
}

fn features() -> u32 {
    unsafe extern "C" {
        fn memset(out: &mut [u32; 4], byte: i32, len: usize);
    }
    *FEATURES.get_or_init(|| {
        let mut found = [7; 4];
        unsafe { memset(&mut found, 1, 8) };
        note(found[1]) + found[2]
    })
}

fn main() {
    unsafe extern "C" {
        static opterr: AtomicI32;
    }
    println!("{}", unsafe { &opterr }.load(Ordering::Relaxed));
    println!("{:x} {:x}", features(), features());
    println!("{:x}", unsafe { &opterr }.load(Ordering::Relaxed));
}
