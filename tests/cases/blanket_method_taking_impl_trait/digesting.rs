//! A trait of methods taking `impl AsRef<[u8]>`, implemented once for all that have a core, as
//! digest's Digest, a type of its own crate, and a macro that writes such a type where it is used.
pub trait Core: Default {
    fn total(&self) -> u64;
    fn feed(&mut self, data: &[u8]);
}

pub trait Digest: Sized {
    fn new_with_prefix(data: impl AsRef<[u8]>) -> Self;
    fn update(&mut self, data: impl AsRef<[u8]>);
    fn chain_update(self, data: impl AsRef<[u8]>) -> Self;
    fn total_of(&self) -> u64;
}

impl<D: Core> Digest for D {
    fn new_with_prefix(data: impl AsRef<[u8]>) -> Self {
        let mut made = Self::default();
        made.feed(data.as_ref());
        made
    }
    fn update(&mut self, data: impl AsRef<[u8]>) {
        self.feed(data.as_ref());
    }
    fn chain_update(mut self, data: impl AsRef<[u8]>) -> Self {
        self.feed(data.as_ref());
        self
    }
    fn total_of(&self) -> u64 {
        self.total()
    }
}

#[macro_export]
macro_rules! summing {
    ($name:ident, $each:expr) => {
        pub struct $name(pub u64);
        impl Default for $name {
            fn default() -> Self {
                $name(0)
            }
        }
        impl $crate::Core for $name {
            fn total(&self) -> u64 {
                self.0
            }
            fn feed(&mut self, data: &[u8]) {
                for b in data {
                    let each: fn(u8) -> u64 = $each;
                    self.0 += each(*b);
                }
            }
        }
    };
}

/// With a type of this crate under the blanket, rustdoc writes its own copy of each method over the
/// impl's, and that declares no parameter for an `impl Trait`.
#[derive(Default)]
pub struct Own(pub u64);

impl Core for Own {
    fn total(&self) -> u64 {
        self.0
    }
    fn feed(&mut self, data: &[u8]) {
        for b in data {
            self.0 = self.0 * 3 + u64::from(*b);
        }
    }
}
