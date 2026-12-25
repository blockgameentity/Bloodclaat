// A blanket over a program trait, for generic types that implement it, as clap's `AnyValueParser`
// over `EnumValueParser<E>` and `RangedI64ValueParser<T>`.
use std::marker::PhantomData;

trait Typed: Clone {
    fn parse(&self, s: &str) -> u64;
}

trait Parser {
    fn run(&self, s: &str) -> String;
}

impl<P: Typed + Send + Sync + 'static> Parser for P {
    fn run(&self, s: &str) -> String {
        format!("{} {}", s, self.parse(s))
    }
}

trait Width: Clone + Send + Sync + 'static {
    const WIDTH: u64;
}

#[derive(Clone)]
struct Narrow;

impl Width for Narrow {
    const WIDTH: u64 = 8;
}

#[derive(Clone)]
struct Wide;

impl Width for Wide {
    const WIDTH: u64 = 64;
}

#[derive(Clone)]
struct Ranged<T: Width = Narrow> {
    low: u64,
    kind: PhantomData<T>,
}

impl<T: Width> Typed for Ranged<T> {
    fn parse(&self, s: &str) -> u64 {
        self.low + T::WIDTH + s.len() as u64
    }
}

fn main() {
    let parsers: Vec<Box<dyn Parser>> = vec![
        Box::new(Ranged::<Narrow> { low: 1, kind: PhantomData }),
        Box::new(Ranged::<Wide> { low: 2, kind: PhantomData }),
    ];
    for p in &parsers {
        println!("{}", p.run("abc"));
    }
}
