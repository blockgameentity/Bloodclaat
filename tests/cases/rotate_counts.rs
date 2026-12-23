//! Rotate counts larger than the rotated type holds.
pub fn run() -> String {
    let mut out = String::new();
    for x in [1u8, 0x5a, 255] {
        for n in [0u32, 9, 4574] {
            out.push_str(&format!("{} {} {}\n", x.rotate_right(4574), x.rotate_left(n), x.rotate_left(300)));
            out.push_str(&format!("{} {}\n", (x as i16).rotate_left(70000), x.rotate_left(3)));
        }
    }
    out
}
