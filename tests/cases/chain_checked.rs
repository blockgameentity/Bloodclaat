// A function that is there for its bound alone, called on what a method with a parameter of its own makes, and an enum
// of two parameters taken out of its place, one of them given what holds a function.
mod flow {
    pub trait Flow {
        type Item;
        fn step(&mut self) -> Option<Self::Item>;
    }
    pub(crate) fn assert_flow<T, S>(flow: S) -> S
    where
        S: Flow<Item = T>,
    {
        flow
    }
    pub trait FlowExt: Flow {
        fn then<S>(self, other: S) -> Then<Self, S>
        where
            S: Flow<Item = Self::Item>,
            Self: Sized,
        {
            assert_flow(Then::new(self, other))
        }
    }
    impl<T: ?Sized> FlowExt for T where T: Flow {}
    pub struct Then<A, B> {
        first: Option<A>,
        second: B,
    }
    impl<A: Flow, B: Flow<Item = A::Item>> Then<A, B> {
        pub fn new(first: A, second: B) -> Self {
            Self { first: Some(first), second }
        }
    }
    impl<A: Flow, B: Flow<Item = A::Item>> Flow for Then<A, B> {
        type Item = A::Item;
        fn step(&mut self) -> Option<Self::Item> {
            if let Some(first) = self.first.as_mut() {
                if let Some(item) = first.step() {
                    return Some(item);
                }
                self.first = None;
            }
            self.second.step()
        }
    }
    pub struct Items<I>(pub I);
    impl<I: Iterator> Flow for Items<I> {
        type Item = I::Item;
        fn step(&mut self) -> Option<I::Item> {
            self.0.next()
        }
    }
}
use flow::{Flow, FlowExt, Items};

enum Held<T, R> {
    Value(T),
    Work(R),
    Empty,
}

impl<T, R> Held<T, R> {
    fn take(&mut self) -> Option<T> {
        match self {
            Held::Value(_) => match std::mem::replace(self, Held::Empty) {
                Held::Value(v) => Some(v),
                _ => unreachable!(),
            },
            _ => None,
        }
    }
}

fn main() {
    let mut all = Items(vec![1, 2].into_iter()).then(Items(vec![7].into_iter()));
    while let Some(n) = all.step() {
        print!("{n} ");
    }
    println!();
    let by = 3;
    let mut held: Held<String, Box<dyn Fn(i32) -> i32>> = Held::Value("kept".to_string());
    println!("{:?} {:?}", held.take(), held.take());
    held = Held::Work(Box::new(move |x| x * by));
    println!("{:?}", held.take());
    if let Held::Work(f) = &held {
        println!("{}", f(5));
    }
    let mut plain: Held<Vec<u8>, u32> = Held::Value(vec![1, 2, 3]);
    println!("{:?} {:?}", plain.take(), plain.take());
}
