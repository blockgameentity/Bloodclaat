//! A trait with methods that have type parameters of their own, one of them a default.

pub trait Weigh {
    fn weight(x: u32) -> u64;
}

pub struct Light;
pub struct Heavy;

impl Weigh for Light {
    fn weight(x: u32) -> u64 {
        u64::from(x)
    }
}

impl Weigh for Heavy {
    fn weight(x: u32) -> u64 {
        u64::from(x) * 1000
    }
}

pub trait Scale {
    fn base(&self) -> u32;
    fn measure<W: Weigh>(&self, extra: u32) -> u64;

    fn twice<W: Weigh>(&mut self) -> u64 {
        self.measure::<W>(self.base()) + self.measure::<W>(1)
    }
}
