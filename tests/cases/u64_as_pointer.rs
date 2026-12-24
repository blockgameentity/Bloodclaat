// A `u64` cast to a raw pointer, as a Vulkan handle's `from_raw` does.
struct Handle(*mut u8);

fn from_raw(x: u64) -> Handle {
    Handle(x as _)
}

fn main() {
    let h = from_raw(0x40);
    println!("{} {}", h.0 as u64, from_raw(0).0.is_null());
}
