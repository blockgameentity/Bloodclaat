// A struct with derives that keeps values of associated types of its parameter.
trait Format {
    type Word: std::fmt::Debug + Copy + PartialEq;
    fn zero() -> Self::Word;
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Narrow;

impl Format for Narrow {
    type Word = u16;
    fn zero() -> u16 {
        0
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Header<F: Format> {
    word: F::Word,
    count: u32,
}

#[derive(Debug, Clone)]
struct Table<'a, F: Format> {
    first: &'a F::Word,
    header: Header<F>,
}

fn header<F: Format>(count: u32) -> Header<F> {
    Header { word: F::zero(), count }
}

fn main() {
    let h: Header<Narrow> = header(3);
    let again = h;
    println!("{}", h == again);
    println!("{:?}", again);
    let word = 7u16;
    let t: Table<Narrow> = Table { first: &word, header: h };
    println!("{:?}", t.clone());
    println!("{} {}", t.first, t.header.count);
}
