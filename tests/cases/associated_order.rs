trait Reader {
    type Endian: Copy + std::fmt::Display;
    type Offset: Copy + std::fmt::Display;
    fn endian(&self) -> Self::Endian;
    fn offset(&self) -> Self::Offset;
}

struct Raw;

impl Reader for Raw {
    type Endian = u8;
    type Offset = u64;
    fn endian(&self) -> u8 {
        1
    }
    fn offset(&self) -> u64 {
        2
    }
}

trait Section<R: Reader> {
    fn at(&self) -> R::Offset;
}

struct Frame(u64);

impl Section<Raw> for Frame {
    fn at(&self) -> u64 {
        self.0
    }
}

// The bound of `S` carries `R::Offset`, so the head lists it before `R::Endian`.
fn show<S: Section<R>, R: Reader>(section: &S, reader: &R) {
    println!("{} {} {}", section.at(), reader.endian(), reader.offset());
}

fn main() {
    show(&Frame(9), &Raw);
}
