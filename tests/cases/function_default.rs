// A function named as the default of unwrap_or, as simd_adler32's get_imp answers scalar::update:
// Blood keeps the argument and asks for `move` on the name.
fn twice(n: u32, bytes: &[u8]) -> u32 {
    n * 2 + bytes.len() as u32
}

fn thrice(n: u32, bytes: &[u8]) -> u32 {
    n * 3 + bytes.len() as u32
}

fn wide(on: bool) -> Option<fn(u32, &[u8]) -> u32> {
    if on { Some(thrice) } else { None }
}

fn pick(on: bool) -> fn(u32, &[u8]) -> u32 {
    wide(on).unwrap_or(twice)
}

fn main() {
    println!("{} {}", pick(true)(5, b"ab"), pick(false)(5, b"ab"));
}
