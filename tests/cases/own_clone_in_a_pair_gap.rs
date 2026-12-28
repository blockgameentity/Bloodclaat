//! A pair, and a generic struct, with a part that writes its own `Clone` and counts in it: a copy of the whole would not count.
//@ gap: a clone of what holds a type with a `Clone` of its own
struct Seal(u32);

impl Clone for Seal {
    fn clone(&self) -> Self {
        Seal(self.0 + 1)
    }
}

#[derive(Clone)]
struct Held<T> {
    part: T,
}

fn main() {
    let pair = (Seal(1), 2);
    println!("{}", pair.clone().0 .0);
    println!("{}", Held { part: Seal(4) }.clone().part.0);
}
