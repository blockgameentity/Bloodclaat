//! Where a pointer of the program has the trait itself, pinned it is not what the trait is for: Rust hands on to what it
//! points at, and here a pin is what it holds. So neither the block nor the pin is translated.
//@ gap: a pin of a pointer that has a trait of any pin itself
use std::ops::{Deref, DerefMut};
use std::pin::Pin;

trait Shown {
    fn shown(&self) -> u32;
}

impl<P> Shown for Pin<P>
where
    P: DerefMut,
    P::Target: Shown,
{
    fn shown(&self) -> u32 {
        (**self).shown()
    }
}

struct One(u32);

impl Shown for One {
    fn shown(&self) -> u32 {
        self.0
    }
}

struct Holder(One);

impl Deref for Holder {
    type Target = One;
    fn deref(&self) -> &One {
        &self.0
    }
}

impl DerefMut for Holder {
    fn deref_mut(&mut self) -> &mut One {
        &mut self.0
    }
}

impl Shown for Holder {
    fn shown(&self) -> u32 {
        100
    }
}

fn main() {
    let held = Holder(One(1));
    println!("{}", held.shown());
    println!("{}", Pin::new(held).shown());
}
