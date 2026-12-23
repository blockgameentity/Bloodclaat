trait Store: Copy + std::fmt::Debug {
    const NAME: u8;
    fn double(&self) -> Self;
    fn wide(&self) -> u64;
}

impl Store for u32 {
    const NAME: u8 = 32;
    fn double(&self) -> u32 {
        *self * 2
    }

    fn wide(&self) -> u64 {
        *self as u64
    }
}

impl Store for u8 {
    const NAME: u8 = 8;
    fn double(&self) -> u8 {
        self.wrapping_mul(2)
    }

    fn wide(&self) -> u64 {
        *self as u64
    }
}

trait View {
    type Store: Store;
    fn first(&self) -> Self::Store;
}

impl View for [u32; 2] {
    type Store = u32;
    fn first(&self) -> u32 {
        self[0]
    }
}

impl View for u8 {
    type Store = u8;
    fn first(&self) -> u8 {
        *self
    }
}

struct Slice<T: Store> {
    value: T,
}

// Reads a constant of its parameter, so it is written once per type.
trait Kind {
    fn bits(&self) -> u8;
    fn twice(&self) -> u64;
    fn plus<N: Into<u64>>(&self, n: N) -> u64;
}

impl<T: Store> Kind for Slice<T> {
    fn bits(&self) -> u8 {
        T::NAME
    }
    fn twice(&self) -> u64 {
        let twice = self.value.double();
        twice.wide()
    }
    fn plus<N: Into<u64>>(&self, n: N) -> u64 {
        self.value.wide() + n.into()
    }
}

fn describe<S: Kind>(s: &S) -> u8 {
    println!("{} {}", s.twice(), s.plus(1u8));
    s.bits()
}

struct Holder<A: View>(A);

trait Show {
    fn show(&self) -> u8;
}

// A method of a trait's `impl` is not copied, and the type it gives names `A::Store`.
impl<A: View> Show for Holder<A> {
    fn show(&self) -> u8 {
        let s: Slice<A::Store> = Slice { value: self.0.first() };
        describe(&s)
    }
}

fn main() {
    let pair: [u32; 2] = [5, 6];
    println!("{}", Holder(pair).show());
    let byte: u8 = 200;
    println!("{}", Holder(byte).show());
}
