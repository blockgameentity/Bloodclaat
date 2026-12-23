trait Offset: Copy + std::fmt::Debug {
    fn from_u8(n: u8) -> Self;
    fn add(self, other: Self) -> Self;
}

impl Offset for u32 {
    fn from_u8(n: u8) -> u32 {
        n as u32
    }

    fn add(self, other: u32) -> u32 {
        self + other
    }
}

trait Reader: Clone {
    type Offset: Offset;
    fn take(&mut self) -> u8;
}

#[derive(Clone)]
struct Bytes(Vec<u8>);

impl Reader for Bytes {
    type Offset = u32;
    fn take(&mut self) -> u8 {
        self.0.pop().unwrap_or(0)
    }
}

struct Header<R, Off = <R as Reader>::Offset>
where
    R: Reader<Offset = Off>,
    Off: Offset,
{
    offset: Off,
    rest: R,
}

// Binds nothing, so its head has a parameter of its own for `R::Offset`.
fn read_offset<R: Reader>(input: &mut R) -> R::Offset {
    R::Offset::from_u8(input.take())
}

fn parse<R, Off>(mut input: R, base: Off) -> Header<R>
where
    R: Reader<Offset = Off>,
    Off: Offset,
{
    let first = input.take();
    let second = read_offset(&mut input);
    let offset = base.add(R::Offset::from_u8(first)).add(second);
    Header { offset, rest: input }
}

fn main() {
    let mut h = parse(Bytes(vec![7, 3, 5]), 100u32);
    println!("{:?} {}", h.offset, h.rest.take());
}
