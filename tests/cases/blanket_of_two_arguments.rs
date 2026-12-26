//! Two blanket impls of a generic trait at two arguments, as vsimd's `Scalable<V128>` and
//! `Scalable<V256>`: their methods, one name each, meet on the same type.

pub trait Narrow: Copy {
    fn one(self) -> u32;
}

pub trait Broad: Copy {
    fn two(self) -> u64;
}

#[derive(Clone, Copy)]
pub struct Avx(u32);

impl Narrow for Avx {
    fn one(self) -> u32 {
        self.0
    }
}

impl Broad for Avx {
    fn two(self) -> u64 {
        u64::from(self.0) * 2
    }
}

pub trait Scalable<V>: Copy {
    fn splat(self, x: u8) -> V;
}

impl<S: Narrow> Scalable<u32> for S {
    fn splat(self, x: u8) -> u32 {
        println!("narrow {x}");
        u32::from(x) + self.one()
    }
}

impl<S: Broad> Scalable<u64> for S {
    fn splat(self, x: u8) -> u64 {
        println!("broad {x}");
        u64::from(x) + self.two()
    }
}

fn both<S: Scalable<u32> + Scalable<u64>>(s: S) -> (u32, u64) {
    let a: u32 = s.splat(1);
    let b: u64 = s.splat(2);
    (a, b)
}

pub fn run() -> String {
    format!("{:?}", both(Avx(7)))
}
