//@ gap: Shared.chained: unlinkable_made_a_dyn_gap::Link#2 is or holds a generic type that holds itself, which Blood does not link
//! A generic type that holds itself and is not copied, made a `dyn` in one function: that function is the gap. The `dyn`
//! has no variant for it and stays, with all that holds one, so what else is made into it translates.
trait Shape {
    fn area(&self) -> u32;
}

// Nothing copies a type with a constant parameter, so this one cannot be written.
struct Link<T, const N: usize> {
    next: Option<Box<Link<T, N>>>,
    of: Box<dyn Shape>,
    values: [T; N],
}

impl<const N: usize> Shape for Link<u32, N> {
    fn area(&self) -> u32 {
        self.values.iter().sum::<u32>() + self.of.area() + self.next.as_ref().map_or(0, |n| n.area())
    }
}

struct Leaf(u32);

impl Shape for Leaf {
    fn area(&self) -> u32 {
        self.0
    }
}

struct Shared {
    of: Box<dyn Shape>,
}

impl Shared {
    fn leaf(n: u32) -> Shared {
        Shared { of: Box::new(Leaf(n)) }
    }

    fn chained(n: u32) -> Shared {
        Shared { of: Box::new(Link { next: None, of: Box::new(Leaf(n)), values: [n, n] }) }
    }
}

fn main() {
    println!("{}", Shared::leaf(3).of.area());
    println!("{}", Shared::chained(4).of.area());
}
