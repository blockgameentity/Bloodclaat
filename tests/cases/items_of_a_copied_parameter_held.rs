// An iterator over a slice of a parameter that is Copy, held as a value, as zerovec's `ZeroSliceIter`.
trait Code: Copy {
    fn code(self) -> u32;
}

impl Code for u8 {
    fn code(self) -> u32 {
        self as u32
    }
}

impl Code for char {
    fn code(self) -> u32 {
        self as u32
    }
}

struct Codes<'a, T> {
    of: std::slice::Iter<'a, T>,
}

impl<T: Code> Iterator for Codes<'_, T> {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        self.of.next().map(|x| x.code())
    }
}

struct Text<T> {
    items: Vec<T>,
}

impl<T: Code> Text<T> {
    fn codes(&self) -> Codes<'_, T> {
        Codes { of: self.items.iter() }
    }
}

// So of what its trait binds, which the trait asks to be Copy.
trait Kept: Copy {
    type Raw: Code;
    fn raw(self) -> Self::Raw;
}

impl Kept for u32 {
    type Raw = u8;
    fn raw(self) -> u8 {
        self as u8
    }
}

struct Raws<T: Kept> {
    items: Vec<T::Raw>,
}

struct RawIter<'a, T: Kept>(std::slice::Iter<'a, T::Raw>);

impl<T: Kept> Raws<T> {
    fn as_raw(&self) -> &[T::Raw] {
        &self.items
    }
    fn iter<'a>(&'a self) -> RawIter<'a, T> {
        RawIter(self.as_raw().iter())
    }
}

fn main() {
    let raws = Raws::<u32> { items: vec![7u32.raw(), 9u32.raw()] };
    let mut all = raws.iter();
    println!("{:?} {:?}", all.0.next().map(|x| x.code()), all.0.next().map(|x| x.code()));
    let a = Text { items: vec![1u8, 2, 3] };
    let b = Text { items: vec!['a', 'b'] };
    println!("{} {}", a.codes().sum::<u32>(), b.codes().sum::<u32>());
    let mut it = b.codes();
    println!("{:?} {:?} {:?}", it.next(), it.next(), it.next());
}
