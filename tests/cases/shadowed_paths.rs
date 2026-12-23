//! Locals named like the first word of a path the translation writes.
pub fn run() -> String {
    let mut out = String::new();
    for std in [1u32, u32::MAX] {
        let shadowed_paths = std.checked_add(u32::MAX).unwrap_or(u32::MAX);
        let (sum, over) = shadowed_paths.overflowing_add(std);
        out.push_str(&format!("{} {} {}\n", sum, over, std.pow(2)));
    }
    out
}
