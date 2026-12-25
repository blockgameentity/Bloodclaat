// `self.obj.as_ref().unwrap()` answered as `&W`, as flate2's zio::Writer::get_ref.
struct Writer<W> {
    obj: Option<W>,
}

impl<W: Clone> Writer<W> {
    fn get_ref(&self) -> &W {
        self.obj.as_ref().unwrap()
    }
}

#[derive(Clone)]
struct Sink {
    name: String,
    total: u32,
}

fn main() {
    let bytes = Writer { obj: Some(vec![1u8, 2]) };
    println!("{:?} {}", bytes.get_ref(), bytes.get_ref().len());
    let sink = Writer { obj: Some(Sink { name: "a".to_string(), total: 4 }) };
    let held = sink.get_ref();
    println!("{} {}", held.name, held.total);
}
