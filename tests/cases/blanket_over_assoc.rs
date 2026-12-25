//! A blanket over a bound that fixes its second parameter by an associated type, written for
//! structs with and without type arguments, as clap's `AnyValueParser` over `TypedValueParser`.
//! What needs effects is written apart for each copy, under a name of its own; a call of it through
//! a parameter is a gap.
//@ gap: call on a type parameter of a trait method that needs effects

use std::fmt::Display;

trait Typed: Clone {
    type Value: Display + Clone;
    fn make(&self) -> Self::Value;
}

trait Erased {
    fn show(&self, name: &str) -> String;
    /// The name `Typed` has too, asked of it from the blanket.
    fn make(&self) -> String;
}

impl<T, P> Erased for P
where
    T: Display + Clone,
    P: Typed<Value = T>,
{
    fn show(&self, name: &str) -> String {
        let value: T = Typed::make(self);
        format!("{name}={value};")
    }

    fn make(&self) -> String {
        format!("<{}>", Typed::make(self))
    }
}

#[derive(Clone)]
struct Text;

impl Typed for Text {
    type Value = String;
    fn make(&self) -> String {
        "text".to_string()
    }
}

#[derive(Clone)]
struct Ranged<N>(N);

impl<N: Display + Clone> Typed for Ranged<N> {
    type Value = N;
    fn make(&self) -> N {
        eprintln!("ranged");
        self.0.clone()
    }
}

pub fn run() -> String {
    let mut out = Text.show("t");
    out += &Ranged(5u8).show("a");
    out += &Ranged(700u16).show("b");
    out += &Erased::make(&Text);
    out
}
