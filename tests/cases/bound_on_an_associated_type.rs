trait Mask: Copy {
    fn bits(self) -> u32;
}

trait Eq2: Copy {
    type Found: Mask;
    fn mask(self) -> Self::Found;
}

trait Vector: Copy {
    type Eq: Eq2;
    fn splat(x: u8) -> Self;
    fn eq(self) -> Self::Eq;
}

#[derive(Clone, Copy)]
struct M(u32);

impl Mask for M {
    fn bits(self) -> u32 {
        self.0
    }
}

#[derive(Clone, Copy)]
struct V(u8);

impl Eq2 for V {
    type Found = M;
    fn mask(self) -> M {
        M(u32::from(self.0) * 2)
    }
}

impl Vector for V {
    type Eq = V;
    fn splat(x: u8) -> V {
        V(x)
    }
    fn eq(self) -> V {
        self
    }
}

struct One<T> {
    v: T,
    n: u8,
}

impl<T: Vector> One<T> {
    fn new(n: u8) -> One<T> {
        One { v: T::splat(n), n }
    }

    // What reads the mask through the generic type is not handled: nothing names it there.
    fn needle(&self) -> u8 {
        self.n
    }

}

struct Finder(One<V>);

impl Finder {
    fn new(n: u8) -> Finder {
        Finder(One::<V>::new(n))
    }
}

fn main() {
    let f = Finder::new(3);
    println!("{} {}", f.0.needle(), f.0.v.eq().mask().bits());
}
