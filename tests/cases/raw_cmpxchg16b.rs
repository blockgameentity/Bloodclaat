use std::sync::atomic::Ordering;

fn swap(at: *mut u128, expected: u128, new: u128) -> u128 {
    unsafe { std::arch::x86_64::cmpxchg16b(at, expected, new, Ordering::SeqCst, Ordering::SeqCst) }
}

fn show(x: u128) {
    println!("{} {}", (x >> 64) as u64, x as u64);
}

fn main() {
    let layout = std::alloc::Layout::from_size_align(16, 16).unwrap();
    let at = unsafe { std::alloc::alloc_zeroed(layout) } as *mut u128;
    let value = (5u128 << 64) | 7;
    show(swap(at, 0, value));
    let there = swap(at, 1, 2);
    show(there);
    println!("{}", there == value);
    show(swap(at, value, value + 1));
    show(swap(at, 0, 0));
    let bytes = swap(at, 0, 0).to_le_bytes();
    println!("{} {}", bytes[0], bytes[8]);
    unsafe { std::alloc::dealloc(at as *mut u8, layout) };
}
