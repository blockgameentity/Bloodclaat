// `T::make` through a bound, where the impls of several types read alike in Blood: `u32` beside
// `NonZeroU32`, `String` beside `Box<str>`, as serde's `Deserialize` through a `PhantomData<T>`.
use std::marker::PhantomData;
use std::num::NonZeroU32;

trait Make {
    fn make<S: Source>(source: &S) -> Self;
}

trait Source {
    fn number(&self) -> u32;
}

struct Seven;

impl Source for Seven {
    fn number(&self) -> u32 {
        7
    }
}

impl Make for u32 {
    fn make<S: Source>(source: &S) -> u32 {
        source.number()
    }
}

impl Make for NonZeroU32 {
    fn make<S: Source>(source: &S) -> NonZeroU32 {
        NonZeroU32::new(source.number() + 1).unwrap()
    }
}

impl Make for String {
    fn make<S: Source>(source: &S) -> String {
        format!("owned {}", source.number())
    }
}

impl Make for Box<str> {
    fn make<S: Source>(source: &S) -> Box<str> {
        format!("boxed {}", source.number()).into_boxed_str()
    }
}

trait Seed {
    type Value;
    fn plant<S: Source>(self, source: &S) -> Self::Value;
}

impl<T: Make> Seed for PhantomData<T> {
    type Value = T;
    fn plant<S: Source>(self, source: &S) -> T {
        T::make(source)
    }
}

fn take<T: Seed>(seed: T) -> T::Value {
    seed.plant(&Seven)
}

fn main() {
    println!("{}", take(PhantomData::<u32>));
    println!("{}", take(PhantomData::<String>));
    println!("{}", take(PhantomData::<NonZeroU32>));
    println!("{}", take(PhantomData::<Box<str>>));
}
