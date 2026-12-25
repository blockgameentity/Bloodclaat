// A chain boxed inside a generic impl names its parameter, which the object's struct cannot: the impl
// is written once per type, where the parameter is known.
use std::marker::PhantomData;

trait Listed: Sized {
    fn all() -> Vec<Self>;
    fn number(&self) -> u32;
}

struct Two(u32);

impl Listed for Two {
    fn all() -> Vec<Self> {
        vec![Two(1), Two(2)]
    }

    fn number(&self) -> u32 {
        self.0
    }
}

trait Parser {
    fn numbers(&self) -> Box<dyn Iterator<Item = u32>>;
}

struct Of<E>(PhantomData<E>);

impl<E: Listed + 'static> Parser for Of<E> {
    fn numbers(&self) -> Box<dyn Iterator<Item = u32>> {
        Box::new(E::all().into_iter().map(|e| e.number()))
    }
}

fn main() {
    let of: Of<Two> = Of(PhantomData);
    for x in of.numbers() {
        println!("{x}");
    }
}
