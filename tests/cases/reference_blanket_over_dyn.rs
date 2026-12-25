//! A trait implemented for `&A`, which only passes on, and for an `Arc` of a trait object whose
//! trait requires it: one `impl` stands, since all three are one type here.
use std::sync::Arc;

trait Amount {
    fn amount<V: Into<u32>>(&self, v: V) -> u32;
}
struct Times(u32);
impl Amount for Times {
    fn amount<V: Into<u32>>(&self, v: V) -> u32 {
        self.0 * v.into()
    }
}

mod walk {
    pub trait Step {
        fn start(&self) -> u32;
        fn next(&self, at: u32) -> u32;
        fn run(&self, n: u32) -> u32 {
            let mut at = self.start();
            for _ in 0..n {
                at = self.next(at);
            }
            at
        }
        fn then<T: super::Amount>(&self, last: T) -> u32
        where
            Self: Sized,
        {
            self.next(last.amount(1u8))
        }
    }

    impl<'a, A: Step + ?Sized> Step for &'a A {
        fn start(&self) -> u32 {
            (**self).start()
        }
        fn next(&self, at: u32) -> u32 {
            (**self).next(at)
        }
        fn run(&self, n: u32) -> u32 {
            (**self).run(n)
        }
    }

    pub fn twice<S: Step>(s: S) -> u32 {
        s.run(2)
    }
}

use walk::Step;

trait Walker: Step + Send + Sync {}

struct Add(u32);
struct Mul(u32);

impl Step for Add {
    fn start(&self) -> u32 {
        1
    }
    fn next(&self, at: u32) -> u32 {
        at + self.0
    }
}
impl Step for Mul {
    fn start(&self) -> u32 {
        2
    }
    fn next(&self, at: u32) -> u32 {
        at * self.0
    }
}
impl<A: Step + Send + Sync + 'static> Walker for A {}

impl Step for Arc<dyn Walker> {
    fn start(&self) -> u32 {
        (**self).start()
    }
    fn next(&self, at: u32) -> u32 {
        (**self).next(at)
    }
    fn run(&self, n: u32) -> u32 {
        (**self).run(n)
    }
}

fn main() {
    let walkers: Vec<Arc<dyn Walker>> = vec![Arc::new(Add(5)), Arc::new(Mul(7))];
    for w in &walkers {
        println!("{} {} {}", walk::twice(w), walk::twice(w.clone()), walk::twice(&**w));
    }
    let a = Add(3);
    println!("{} {}", walk::twice(&a), a.then(Times(10)));
}
