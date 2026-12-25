//@ gap-beside: a `&mut` answered out of a copy
// A method called on what `get_mut` lends out of an Option, as on flate2's zio::Writer::get_mut: it has
// to reach the value the struct holds. The same written out, for the place itself.
struct Writer<W> {
    obj: Option<W>,
}

impl<W: Clone> Writer<W> {
    fn get_mut(&mut self) -> &mut W {
        self.obj.as_mut().unwrap()
    }
}

fn main() {
    let mut bytes = Writer { obj: Some(vec![1u8]) };
    bytes.obj.as_mut().unwrap().push(2);
    bytes.get_mut().push(3);
    println!("{:?}", bytes.obj);
}
