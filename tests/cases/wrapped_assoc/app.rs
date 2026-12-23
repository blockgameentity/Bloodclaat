trait Layout {
    type Meta: Copy + Into<u64>;
    fn fits(&self, meta: Self::Meta) -> bool;
}

struct Cell<T>(T);

struct Byte;

impl Layout for Byte {
    type Meta = u32;
    fn fits(&self, meta: u32) -> bool {
        meta < 10
    }
}

impl<T: Layout> Layout for Cell<T> {
    type Meta = T::Meta;
    fn fits(&self, meta: Self::Meta) -> bool {
        self.0.fits(meta)
    }
}

fn check<L: Layout>(of: &L, meta: L::Meta) -> bool {
    of.fits(meta)
}

fn wrapped<T: Layout>(of: T, meta: T::Meta) -> bool {
    check(&Cell(of), meta)
}

pub fn run() -> String {
    format!("{} {} {}", wrapped(Byte, 4), check(&Cell(Byte), 3), check(&Cell(Cell(Byte)), 12))
}
