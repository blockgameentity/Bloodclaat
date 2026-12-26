//! An associated type whose bound gives another trait's associated type a value named through `Self`,
//! as `digest`'s `EagerHash::Core` that `hmac` is over.
pub trait Sizes {
    const N: usize;
}

pub trait SizeUser {
    type Size;
}

pub trait SmallSizeUser: SizeUser<Size = <Self as SmallSizeUser>::_Size> {
    type _Size: Sizes;
}

impl<T: SizeUser> SmallSizeUser for T
where
    T::Size: Sizes,
{
    type _Size = T::Size;
}

pub trait Marker {
    fn name(&self) -> String {
        "marked".to_string()
    }
}

pub trait Update {
    fn update(&mut self, bytes: &[u8]);
    fn sum(&self) -> u32;
}

/// Says whose core a core is, as `protobuf`'s `RuntimeTypeTrait<Value = Self>`.
pub trait CoreOf {
    type Whole;
    fn whole(&self) -> Self::Whole;
}

pub trait EagerHash: SmallSizeUser + Clone {
    type Core: CoreOf<Whole = Self> + Marker + Update + SmallSizeUser<_Size = <Self as SmallSizeUser>::_Size> + Default + Clone;
}

#[derive(Clone)]
pub struct Sixteen;
impl Sizes for Sixteen {
    const N: usize = 16;
}

#[derive(Clone)]
pub struct Sum;
impl SizeUser for Sum {
    type Size = Sixteen;
}

#[derive(Clone, Default)]
pub struct SumCore(u32);
impl SizeUser for SumCore {
    type Size = Sixteen;
}
impl CoreOf for SumCore {
    type Whole = Sum;
    fn whole(&self) -> Sum {
        Sum
    }
}
impl Marker for SumCore {}
impl Update for SumCore {
    fn update(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.0 = self.0.wrapping_mul(31).wrapping_add(*b as u32);
        }
    }
    fn sum(&self) -> u32 {
        self.0
    }
}
impl Marker for Sum {}
impl EagerHash for Sum {
    type Core = SumCore;
}

pub struct Hmac<D: EagerHash> {
    inner: D::Core,
    outer: D::Core,
}

impl<D: EagerHash> Marker for Hmac<D> {}

impl<D: EagerHash> Update for Hmac<D> {
    fn update(&mut self, bytes: &[u8]) {
        self.inner.update(bytes);
    }
    fn sum(&self) -> u32 {
        let mut last = self.outer.clone();
        last.update(&self.inner.sum().to_be_bytes());
        last.sum()
    }
}

impl<D: EagerHash> Hmac<D> {
    pub fn new(mut inner: D::Core, mut outer: D::Core, key: &[u8]) -> Self {
        inner.update(key);
        outer.update(&[key.len() as u8]);
        Hmac { inner, outer }
    }
}

fn main() {
    let mut mac = Hmac::<Sum>::new(SumCore(0), SumCore(1), b"key");
    mac.update(b"text");
    println!("{} {}", mac.sum(), mac.name());
    println!("{}", SumCore(3).whole().name());
    println!("{}", <<Sum as SizeUser>::Size as Sizes>::N);
}
