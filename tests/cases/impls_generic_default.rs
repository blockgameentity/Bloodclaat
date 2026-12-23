//! `Default` written for generic types, reached by name, by the type a `let` wants and by a bound.
struct Bag<T> {
    items: Vec<T>,
    taken: u32,
}

impl<T> Default for Bag<T> {
    fn default() -> Self {
        Bag { items: Vec::new(), taken: 7 }
    }
}

struct Pair<A, B> {
    first: A,
    second: B,
}

impl<A: Default, B: Default> Default for Pair<A, B> {
    fn default() -> Self {
        Pair { first: A::default(), second: B::default() }
    }
}

fn made<T: Default>() -> T {
    T::default()
}

struct Holder {
    bag: Bag<u64>,
}

fn main() {
    let a: Bag<u64> = Bag::default();
    let b = Bag::<u32>::default();
    let c: Bag<u64> = Default::default();
    let d = made::<Bag<u8>>();
    let p: Pair<u32, Bag<u8>> = Pair::default();
    let h = Holder { bag: Default::default() };
    println!("{} {} {} {}", a.taken, a.items.len(), b.taken, c.taken);
    println!("{} {} {} {}", d.taken, p.first, p.second.taken, h.bag.items.len());
}
