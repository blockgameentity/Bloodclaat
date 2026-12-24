use std::fmt::Debug;

trait Endian: Debug + Default + Copy + 'static {
    fn big(self) -> bool;
}

#[derive(Debug, Default, Clone, Copy)]
struct Little;

impl Endian for Little {
    fn big(self) -> bool {
        false
    }
}

#[derive(Clone, Copy)]
struct Bytes<E: Endian>(u8, E);

impl<E: Endian> Debug for Bytes<E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Bytes({} {})", self.0, self.1.big())
    }
}

#[derive(Debug)]
struct Header<E: Endian> {
    kind: Bytes<E>,
}

fn main() {
    println!("{:?}", Header { kind: Bytes(3, Little) });
    relocated();
}

// A bound that names an associated type has no parameter in the derived impl.
trait Reader: Debug + Clone {
    type Offset: Debug + Clone;
}

trait Relocate<O>: Debug + Clone {}

#[derive(Debug, Clone)]
struct Plain;

impl Reader for Plain {
    type Offset = u32;
}

impl Relocate<u32> for Plain {}

#[derive(Debug)]
struct Relocated<R: Reader, T: Relocate<R::Offset>> {
    reader: R,
    by: T,
}

fn relocated() {
    println!("{:?}", Relocated { reader: Plain, by: Plain });
}
