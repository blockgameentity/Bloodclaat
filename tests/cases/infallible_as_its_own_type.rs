//! An impl for `Infallible` that names itself for an associated type, as powerfmt's `SmartDisplay`.
use std::convert::Infallible;

struct Metadata<T: Shown + ?Sized> {
    width: usize,
    inner: T::Metadata,
}

trait Shown {
    type Metadata;
    fn metadata(&self, wide: bool) -> Metadata<Self>;
    fn shown(&self, metadata: Metadata<Self>) -> usize {
        metadata.width
    }
}

impl Shown for Infallible {
    type Metadata = Self;
    fn metadata(&self, _: bool) -> Metadata<Self> {
        match *self {}
    }
}

impl Shown for bool {
    type Metadata = u8;
    fn metadata(&self, wide: bool) -> Metadata<Self> {
        Metadata { width: if wide { 8 } else { 5 - usize::from(*self) }, inner: 3 }
    }
}

fn width(of: Result<bool, Infallible>) -> usize {
    match of {
        Ok(b) => b.shown(b.metadata(false)) + usize::from(b.metadata(true).inner),
        Err(e) => match e {},
    }
}

pub fn run() -> String {
    format!("{} {}", width(Ok(true)), width(Ok(false)))
}
