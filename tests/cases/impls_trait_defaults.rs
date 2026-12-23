//! Trait parameters left to their defaults, in bounds, supertraits and implementations.
trait Combine<Rhs = Self, Output = Self> {
    fn combine(&self, rhs: Rhs) -> Output;
}

trait Value: Combine + Copy {
    fn get(&self) -> u32;
}

#[derive(Clone, Copy)]
struct N(u32);

impl Combine for N {
    fn combine(&self, rhs: N) -> N {
        N(self.0 + rhs.0)
    }
}

impl Value for N {
    fn get(&self) -> u32 {
        self.0
    }
}

fn total<V: Value>(a: V, b: V) -> u32 {
    a.combine(b).get()
}

fn main() {
    println!("{} {}", N(4).combine(N(4)).get(), total(N(2), N(5)));
}
