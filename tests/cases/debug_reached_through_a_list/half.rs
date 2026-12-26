// A number whose `Debug` is that of another, reached only through a list of them in another crate's derive.
pub use binary16::f16;

mod binary16 {
use std::fmt;

#[allow(non_camel_case_types)]
#[derive(Clone, Copy, Default)]
#[repr(transparent)]
pub struct f16(u16);

impl f16 {
    pub const fn from_bits(bits: u16) -> f16 {
        f16(bits)
    }
    pub fn to_f32(self) -> f32 {
        self.0 as f32 / 256.0
    }
}

impl fmt::Debug for f16 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> Result<(), fmt::Error> {
        fmt::Debug::fmt(&self.to_f32(), f)
    }
}

impl fmt::Display for f16 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> Result<(), fmt::Error> {
        fmt::Display::fmt(&self.to_f32(), f)
    }
}
}
