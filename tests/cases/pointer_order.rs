// `Ord::min` and `max` of raw pointers, which go by address.
fn held(at: *const u8, step: usize, end: *const u8) -> *const u8 {
    Ord::min(at.wrapping_add(step), end)
}

fn main() {
    let start = 0x1000 as *const u8;
    let end = 0x1010 as *const u8;
    for step in [0usize, 3, 16, 40] {
        println!("{} {}", held(start, step, end) as usize, start.wrapping_add(step).max(end) as usize);
    }
}
