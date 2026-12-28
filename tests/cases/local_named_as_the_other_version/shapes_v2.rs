//! The newer version, with the same names and other answers.
pub trait Grow { fn grow(&mut self, by: u32); }
impl Grow for u32 { fn grow(&mut self, by: u32) { *self *= by; } }
pub fn unit() -> u32 { 2 }
