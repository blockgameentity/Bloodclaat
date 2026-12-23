//! A trait argument defaulted to an associated type, and a binding that settles one that the trait
//! asks something of.
trait Fallible {
    type Error: Copy;
    fn error(&self) -> Self::Error;
}

trait Context<E = <Self as Fallible>::Error>: Fallible {
    fn wrap(&self, e: E) -> E;
}

trait Layout {
    type Meta: Copy;
    type Uninit: Layout<Meta = Self::Meta>;
    fn size(&self) -> u32;
}

struct One(u32);

impl Fallible for One {
    type Error = u32;
    fn error(&self) -> u32 {
        self.0
    }
}

impl Context<u32> for One {
    fn wrap(&self, e: u32) -> u32 {
        e + self.0
    }
}

struct Byte;

impl Layout for Byte {
    type Meta = u32;
    type Uninit = Byte;
    fn size(&self) -> u32 {
        1
    }
}

fn run<C: Context>(c: &C) -> C::Error {
    c.wrap(c.error())
}

fn both<S: Layout, D: Layout<Meta = S::Meta>>(s: &S, d: &D) -> u32 {
    s.size() + d.size()
}

fn main() {
    println!("{} {}", run(&One(3)), both(&Byte, &Byte));
}
