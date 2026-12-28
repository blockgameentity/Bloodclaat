//@ gap: a `RefCell` of what lends bytes, written through `&`
// Writing to what lends bytes through `&self`: no cell keeps a view, and the field itself is only lent there.
use std::cell::RefCell;

struct Rest<'i> { bytes: &'i [u8] }

impl<'i> Rest<'i> {
    fn next(&mut self) -> u8 {
        let first = self.bytes[0];
        self.bytes = &self.bytes[1..];
        first
    }
}

struct Reader<'i> { rest: RefCell<Rest<'i>> }

impl<'i> Reader<'i> {
    fn next(&self) -> u8 {
        self.rest.borrow_mut().next()
    }
}

fn main() {
    let from = vec![1, 2, 3];
    let reader = Reader { rest: RefCell::new(Rest { bytes: &from }) };
    println!("{} {}", reader.next(), reader.next());
}
