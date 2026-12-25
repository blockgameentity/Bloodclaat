//! A trait object over the copies of a blanket for one struct at several arguments, whose methods need
//! effects: each variant calls the copy for its own argument, as clap's ranged value parsers.

use std::fmt::Display;

trait Typed: Clone {
    type Value: Display + Clone;
    fn make(&self) -> Self::Value;
}

trait Erased {
    fn show(&self, name: &str) -> String;
}

impl<T, P> Erased for P
where
    T: Display + Clone,
    P: Typed<Value = T>,
{
    fn show(&self, name: &str) -> String {
        let value: T = self.make();
        format!("{name}={value};")
    }
}

#[derive(Clone)]
struct Ranged<N>(N, Vec<u8>);

impl<N: Display + Copy> Typed for Ranged<N> {
    type Value = N;
    fn make(&self) -> N {
        let one = self.1[0];
        let first: *const u8 = &one;
        assert!(unsafe { *first } == 1);
        self.0
    }
}

pub fn run() -> String {
    let erased: Vec<Box<dyn Erased>> = vec![Box::new(Ranged(5u8, vec![1])), Box::new(Ranged(700u16, vec![1]))];
    let mut out = String::new();
    for e in &erased {
        out += &e.show("a");
    }
    out
}
