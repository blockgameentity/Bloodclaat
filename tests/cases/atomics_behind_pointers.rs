use std::alloc::{alloc, dealloc, Layout};
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU8, AtomicU64, Ordering};

#[repr(C)]
struct Shared {
    ready: AtomicBool,
    small: AtomicU8,
    signed: AtomicI32,
    total: AtomicU64,
}

fn operand(v: u64) -> u64 {
    println!("operand {}", v);
    v
}

fn main() {
    let layout = Layout::new::<Shared>();
    println!("{} {}", layout.size(), layout.align());
    unsafe {
        let p = alloc(layout).cast::<Shared>();
        (*p).ready.store(false, Ordering::Release);
        (*p).small.store(250, Ordering::SeqCst);
        (*p).signed.store(-7, Ordering::Relaxed);
        (*p).total.store(1, Ordering::Relaxed);
        println!("{}", (*p).small.fetch_add(10, Ordering::SeqCst));
        println!("{}", (*p).small.load(Ordering::Acquire));
        println!("{}", (*p).signed.fetch_sub(3, Ordering::SeqCst));
        println!("{}", (*p).signed.swap(5, Ordering::SeqCst));
        println!("{}", (*p).signed.load(Ordering::SeqCst));
        println!("{}", (*p).total.fetch_or(operand(6), Ordering::SeqCst));
        println!("{}", (*p).total.fetch_xor(3, Ordering::SeqCst));
        println!("{}", (*p).total.fetch_and(6, Ordering::SeqCst));
        for want in [4, 4] {
            match (*p).total.compare_exchange(want, operand(9), Ordering::SeqCst, Ordering::Relaxed) {
                Ok(v) => println!("ok {}", v),
                Err(v) => println!("err {}", v),
            }
        }
        println!("{:?}", (*p).ready.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst));
        println!("{}", (*p).ready.load(Ordering::SeqCst));
        let word = &raw mut (*p).total;
        println!("{}", AtomicU64::from_ptr(word.cast::<u64>()).load(Ordering::SeqCst));
        dealloc(p.cast(), layout);
    }
}
