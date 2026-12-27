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

fn main() {
    let a = Text { items: vec![1u8, 2, 3] };
    let b = Text { items: vec!['a', 'b'] };
    println!("{} {}", a.codes().sum::<u32>(), b.codes().sum::<u32>());
    let mut it = b.codes();
    println!("{:?} {:?} {:?}", it.next(), it.next(), it.next());
}
