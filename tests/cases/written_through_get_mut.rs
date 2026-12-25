//@ gap: a `&mut` answered out of a copy
// `self.obj.as_mut().unwrap()` answered as `&mut W`, as flate2's zio::Writer::get_mut: the value is
// held in a local here, and a write through what is answered would be lost.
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
    bytes.get_mut().push(2);
    println!("{:?}", bytes.obj);
}
