//! A default generic method that hands `PhantomData` to its sibling as the seed, on a type whose
//! sibling never reads it, as serde_core's `UnitOnly`.

use std::marker::PhantomData;

trait Make {
    fn make(byte: u8) -> Self;
}

impl Make for u16 {
    fn make(byte: u8) -> u16 {
        u16::from(byte)
    }
}

trait Source {
    fn byte(&self) -> u8;
}

struct Seven;

impl Source for Seven {
    fn byte(&self) -> u8 {
        7
    }
}

trait Seed {
    type Value;
    fn grow<S: Source>(self, from: S) -> Self::Value;
}

impl<T: Make> Seed for PhantomData<T> {
    type Value = T;
    fn grow<S: Source>(self, from: S) -> T {
        T::make(from.byte())
    }
}

trait Access {
    fn seeded<S: Seed>(self, seed: S) -> Result<S::Value, String>;

    fn plain<T: Make>(self) -> Result<T, String>
    where
        Self: Sized,
    {
        self.seeded(PhantomData)
    }
}

struct UnitOnly;

impl Access for UnitOnly {
    fn seeded<S: Seed>(self, _seed: S) -> Result<S::Value, String> {
        Err("unit".to_string())
    }
}

pub fn run() -> String {
    format!("{:?}", UnitOnly.plain::<u16>())
}
