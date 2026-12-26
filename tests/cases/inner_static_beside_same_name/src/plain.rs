// Named as the pool's own, and nothing but numbers.
struct Slot([u32; 4]);

pub fn sum(more: u32) -> u32 {
    const EMPTY: Slot = Slot([1; 4]);
    EMPTY.0.iter().sum::<u32>() + more
}
