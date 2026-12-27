//@ gap: an `Option` of a slice made from an address, handed to a function that may keep it
//! The same where the function keeps the address: a write to a copy would be lost.
static KEPT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn keep(into: Option<&mut [u8]>) {
    if let Some(memory) = into {
        memory[1] = 3;
        KEPT.store(
            memory.as_mut_ptr() as usize,
            std::sync::atomic::Ordering::Relaxed,
        );
    }
}

fn put(base: *mut u8, mapped: bool) {
    let into = mapped.then(|| unsafe { std::slice::from_raw_parts_mut(base, 4) });
    keep(into)
}

fn main() {
    let mut memory = [0u8; 4];
    put(memory.as_mut_ptr(), true);
    let at = KEPT.load(std::sync::atomic::Ordering::Relaxed) as *mut u8;
    unsafe { *at = 7 };
    println!("{memory:?}");
}
