// A parser picked by a reference to a reference, through a macro of another crate, as clap's
// `value_parser!` is: rustdoc lists no such impl under the type, only under the trait.
use std::marker::PhantomData;

pub struct Infer<T>(PhantomData<T>);

impl<T> Infer<T> {
    pub fn new() -> Self {
        Infer(PhantomData)
    }
}

pub trait Factory {
    type Parser: std::fmt::Display;
    fn parser() -> Self::Parser;
}

impl Factory for String {
    type Parser = u32;
    fn parser() -> u32 {
        7
    }
}

mod private {
    pub trait Sealed {}
    impl<P: super::Factory> Sealed for &&super::Infer<P> {}
}

pub trait ByFactory: private::Sealed {
    type Parser;
    fn value_parser(&self) -> Self::Parser;
}

impl<P: Factory> ByFactory for &&Infer<P> {
    type Parser = P::Parser;
    fn value_parser(&self) -> Self::Parser {
        P::parser()
    }
}

#[macro_export]
macro_rules! parser {
    ($t:ty) => {{
        use $crate::ByFactory;
        let auto = $crate::Infer::<$t>::new();
        (&&&auto).value_parser()
    }};
}
