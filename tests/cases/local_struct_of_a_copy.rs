// A struct declared in a generic impl's body and made by a copy of that body, which lands in
// the trait's module: serde's VecVisitor in `Vec<T>::deserialize`.
use std::marker::PhantomData;

mod de {
    use std::marker::PhantomData;

    pub trait Visitor {
        type Value;
        fn visit(self, input: &[u32]) -> Self::Value;
    }

    pub trait Source {
        fn drive<V: Visitor>(&mut self, visitor: V) -> V::Value;
    }

    pub trait Item {
        fn of(n: u32) -> Self;
    }

    pub trait Parse: Sized {
        fn parse<S: Source>(source: &mut S) -> Self;
    }

    pub mod impls {
        use super::*;

        impl<T: Item> Parse for Vec<T> {
            fn parse<S: Source>(source: &mut S) -> Self {
                struct VecVisitor<T> {
                    marker: PhantomData<T>,
                }
                impl<T: Item> Visitor for VecVisitor<T> {
                    type Value = Vec<T>;
                    fn visit(self, input: &[u32]) -> Vec<T> {
                        let mut out = Vec::new();
                        for &n in input {
                            out.push(T::of(n));
                        }
                        out
                    }
                }
                source.drive(VecVisitor { marker: PhantomData })
            }
        }
    }
}

use de::{Item, Parse, Source, Visitor};

struct Numbers(Vec<u32>);

impl Source for Numbers {
    fn drive<V: Visitor>(&mut self, visitor: V) -> V::Value {
        visitor.visit(&self.0)
    }
}

impl Item for u64 {
    fn of(n: u32) -> u64 {
        n as u64 * 10
    }
}

impl Item for String {
    fn of(n: u32) -> String {
        format!("#{}", n)
    }
}

fn main() {
    let mut source = Numbers(vec![1, 2, 3]);
    let numbers: Vec<u64> = Parse::parse(&mut source);
    let names = <Vec<String> as Parse>::parse(&mut source);
    let _unused: PhantomData<()> = PhantomData;
    println!("{:?} {:?}", numbers, names);
}
