//! A type of a dependency that shares its name with one of std's, which the program uses instead.

pub struct IterMut(pub u32);

/// Nothing names this `IterMut`, so the block is left out, or what it uses would be a gap.
impl Iterator for IterMut {
    type Item = &'static str;
    fn next(&mut self) -> Option<&'static str> {
        Some(std::any::type_name::<IterMut>())
    }
}

pub fn twice(x: u32) -> u32 {
    2 * x
}
