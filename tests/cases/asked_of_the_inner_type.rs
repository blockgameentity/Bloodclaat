//! A type that hands a trait on to what it holds, where that is a type of the same name in another module, as
//! futures' `Flatten` around `flatten::Flatten`: the inner one has no implementation that can be written, and the
//! outer one's does not stand for it.
//@ gap: use of impl Ended for Flatten
pub trait Work {
    type Output;
    fn run(&self) -> Self::Output;
}

impl Work for u32 {
    type Output = u64;
    fn run(&self) -> u64 {
        *self as u64 + 1
    }
}

pub trait Ended {
    fn ended(&self) -> bool;
    fn name(&self) -> String;
}

mod flatten {
    use super::{Ended, Work};

    pub enum Flatten<A, F, B> {
        First(A, F),
        Second(B),
        Empty,
    }

    impl<A: Work, F: Fn(u32) -> A> Ended for Flatten<A, F, A::Output> {
        fn ended(&self) -> bool {
            matches!(self, Flatten::Empty)
        }
        fn name(&self) -> String {
            match self {
                Flatten::First(..) => "first".to_string(),
                Flatten::Second(_) => "second".to_string(),
                Flatten::Empty => "empty".to_string(),
            }
        }
    }
}

pub struct Flatten<A, F, B> {
    inner: flatten::Flatten<A, F, B>,
    pub steps: u32,
}

impl<A, F, B> Ended for Flatten<A, F, B>
where
    flatten::Flatten<A, F, B>: Ended,
{
    fn ended(&self) -> bool {
        self.inner.ended()
    }
    fn name(&self) -> String {
        format!("flatten after {}", self.steps)
    }
}

impl Ended for u32 {
    fn ended(&self) -> bool {
        *self == 0
    }
    fn name(&self) -> String {
        "a number".to_string()
    }
}

/// Both ends of it, so that the outer type is made.
pub fn ends<A: Work + Clone, F: Clone>(a: A, f: F) -> Vec<Flatten<A, F, A::Output>> {
    let last = a.run();
    vec![Flatten { inner: flatten::Flatten::First(a, f), steps: 1 }, Flatten { inner: flatten::Flatten::Second(last), steps: 2 }]
}

fn main() {
    let both = ends(3u32, "none");
    println!("{} {}", both[0].steps, both[1].steps);
    println!("{} {}", 0u32.ended(), 4u32.name());
}
