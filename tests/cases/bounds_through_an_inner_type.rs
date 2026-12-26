//! A type that hands a trait on to the one it holds and says `where Inner<..>: Trait`, as `futures`' `TryFlatten` and
//! `Flatten<St, St::Item>` do: what the inner impl asks of its parameters is asked of the outer type's.
pub trait Steps {
    type Item;
    fn step(&mut self) -> Option<Self::Item>;
}

pub trait Done {
    fn done(&self) -> bool;
}

pub struct Count(u32);

impl Steps for Count {
    type Item = Many;
    fn step(&mut self) -> Option<Many> {
        if self.0 == 0 {
            return None;
        }
        self.0 -= 1;
        Some(Many(self.0))
    }
}

impl Done for Count {
    fn done(&self) -> bool {
        self.0 == 0
    }
}

pub struct Many(u32);

impl Steps for Many {
    type Item = u32;
    fn step(&mut self) -> Option<u32> {
        if self.0 == 0 {
            return None;
        }
        self.0 -= 1;
        Some(self.0 * 10)
    }
}

mod inner {
    use super::{Done, Steps};

    pub struct Flat<S, U> {
        pub of: S,
        pub now: Option<U>,
    }

    impl<S, U> Done for Flat<S, U>
    where
        S: Steps<Item = U> + Done,
        U: Steps,
    {
        fn done(&self) -> bool {
            self.now.is_none() && self.of.done()
        }
    }

    impl<S, U> Steps for Flat<S, U>
    where
        S: Steps<Item = U>,
        U: Steps,
    {
        type Item = U::Item;
        fn step(&mut self) -> Option<U::Item> {
            loop {
                if let Some(mut now) = self.now.take() {
                    if let Some(x) = now.step() {
                        self.now = Some(now);
                        return Some(x);
                    }
                }
                match self.of.step() {
                    Some(next) => self.now = Some(next),
                    None => return None,
                }
            }
        }
    }
}

// Each parameter named by itself.
pub struct Pair<A, B> {
    inner: inner::Flat<A, B>,
}

impl<A, B> Done for Pair<A, B>
where
    inner::Flat<A, B>: Done,
{
    fn done(&self) -> bool {
        self.inner.done()
    }
}

// One more around it.
pub struct Outer<A, B> {
    pair: Pair<A, B>,
}

impl<A, B> Done for Outer<A, B>
where
    Pair<A, B>: Done,
{
    fn done(&self) -> bool {
        self.pair.done()
    }
}

// The second is an associated type of the first.
pub struct Whole<A: Steps> {
    inner: inner::Flat<A, A::Item>,
}

impl<A: Steps> Done for Whole<A>
where
    inner::Flat<A, A::Item>: Done,
{
    fn done(&self) -> bool {
        self.inner.done()
    }
}

fn main() {
    let mut flat = inner::Flat { of: Count(3), now: None };
    while let Some(x) = flat.step() {
        println!("{x} {}", flat.done());
    }
    println!("{}", flat.done());
    let outer = Outer { pair: Pair { inner: flat } };
    println!("{} {}", outer.done(), outer.pair.done());
    let whole = Whole { inner: inner::Flat { of: Count(1), now: None } };
    println!("{}", whole.done());
}
