// Named as the pool's own, and nothing but numbers.
struct Slot([u32; 4]);

pub fn sum(more: u32) -> u32 {
    const EMPTY: Slot = Slot([1; 4]);
    EMPTY.0.iter().sum::<u32>() + more
}

/// std's `Cell`, not the program's own below.
pub fn count() -> u32 {
    use std::cell::Cell;
    thread_local! {
        static SEEN: Cell<u32> = const { Cell::new(0) };
    }
    SEEN.with(|s| {
        s.set(s.get() + 1);
        s.get()
    })
}
