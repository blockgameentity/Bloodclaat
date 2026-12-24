trait Relocate<T> {
    fn relocate(&self, at: T) -> u64;
}

struct Shift(u64);

impl Relocate<u64> for Shift {
    fn relocate(&self, at: u64) -> u64 {
        at + self.0
    }
}

trait Reader {
    type Offset: Copy;
    fn offset(&self) -> Self::Offset;
    fn read(&mut self) -> u64;
}

struct Raw(u64);

impl Reader for Raw {
    type Offset = u64;
    fn offset(&self) -> u64 {
        self.0
    }
    fn read(&mut self) -> u64 {
        self.0 += 1;
        self.0
    }
}

struct Relocated<R: Reader<Offset = u64>, T: Relocate<R::Offset>> {
    reader: R,
    relocate: T,
}

impl<R, T> Reader for Relocated<R, T>
where
    R: Reader<Offset = u64>,
    T: Relocate<R::Offset>,
{
    type Offset = R::Offset;
    fn offset(&self) -> u64 {
        self.relocate.relocate(self.reader.offset())
    }
    fn read(&mut self) -> u64 {
        self.reader.read()
    }
}

fn main() {
    let mut r = Relocated { reader: Raw(5), relocate: Shift(100) };
    println!("{} {} {}", r.offset(), r.read(), r.offset());
}
