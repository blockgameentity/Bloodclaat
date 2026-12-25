//! The address of a local taken for the number it is: it marks how deep the stack is.

fn marked(local: &u8) -> usize {
    std::hint::black_box(local) as *const u8 as usize
}

fn page() -> (usize, usize) {
    let local = 0u8;
    let here = &raw const local as usize;
    (here & !0xFFF, here | 0xFFF)
}

fn main() {
    let frame = 0u8;
    let a = marked(&frame);
    let b = std::hint::black_box(&frame) as *const u8 as usize;
    let n = 5usize;
    let caller = std::hint::black_box(&n) as *const usize as usize;
    let (low, high) = page();
    // The stack grows down and these frames are close.
    println!("{} {} {}", a.abs_diff(b) < 65536, caller.abs_diff(b) < 65536, b.abs_diff(low) < 65536);
    println!("{} {} {n}", high - low, a != 0);
}
