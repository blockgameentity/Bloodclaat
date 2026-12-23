// A function of a trait with a parameter of its own, which takes a value of that parameter and
// not `Self`, called on a type parameter and on a built-in type.
trait Make<I> {
    fn make(x: I) -> Self;
    fn get(&self) -> u64;
}

struct A(u64);
impl Make<u32> for A {
    fn make(x: u32) -> A {
        A(u64::from(x) + 1)
    }
    fn get(&self) -> u64 {
        self.0
    }
}
impl Make<u8> for u64 {
    fn make(x: u8) -> u64 {
        u64::from(x) * 3
    }
    fn get(&self) -> u64 {
        *self
    }
}

fn build<I, E: Make<I>>(x: I) -> u64 {
    E::make(x).get()
}

fn main() {
    println!("{}", build::<u32, A>(5));
    println!("{}", build::<u8, u64>(7));
    println!("{}", <u64 as Make<u8>>::make(2));
}
