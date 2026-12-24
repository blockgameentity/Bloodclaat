// A method picked by how deep a reference is, which only asks the type's own factory, as
// clap's `value_parser!` does: it is written at the call.
use std::marker::PhantomData;

struct Infer<T>(PhantomData<T>);

impl<T> Infer<T> {
    fn new() -> Self {
        Infer(PhantomData)
    }
}

trait Factory {
    type Parser;
    fn parser() -> Self::Parser;
}

impl Factory for String {
    type Parser = u32;
    fn parser() -> u32 {
        7
    }
}

trait ByFactory {
    type Parser;
    fn value_parser(&self) -> Self::Parser;
}

impl<P: Factory> ByFactory for &Infer<P> {
    type Parser = P::Parser;
    fn value_parser(&self) -> Self::Parser {
        P::parser()
    }
}

trait ByDefault {
    fn value_parser(&self) -> u32 {
        1
    }
}

impl<P> ByDefault for Infer<P> {}

pub fn run() -> String {
    let auto = Infer::<String>::new();
    format!("{}", (&&auto).value_parser())
}
