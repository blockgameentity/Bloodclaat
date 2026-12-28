//! `self.0.as_mut().map(|v| &mut **v)` of a boxed field, as protobuf's `MessageField::as_mut`: what is written through it stays.
#[derive(Clone, Debug, Default)]
struct Field<T>(Option<Box<T>>);

impl<T> Field<T> {
    fn some(value: T) -> Field<T> {
        Field(Some(Box::new(value)))
    }

    fn as_ref(&self) -> Option<&T> {
        self.0.as_ref().map(|v| &**v)
    }

    fn as_mut(&mut self) -> Option<&mut T> {
        self.0.as_mut().map(|v| &mut **v)
    }
}

#[derive(Clone, Debug, Default)]
struct Options {
    name: String,
    times: u32,
}

#[derive(Debug, Default)]
struct Message {
    options: Field<Options>,
    size: Field<u32>,
}

fn main() {
    let mut m = Message { options: Field::some(Options { name: "a".to_string(), times: 1 }), size: Field::some(3) };
    if let Some(o) = m.options.as_mut() {
        o.name.push('b');
        o.times += 1;
    }
    m.options.as_mut().unwrap().times *= 10;
    if let Some(s) = m.size.as_mut() {
        *s += 4;
    }
    println!("{:?} {:?}", m, m.options.as_ref().map(|o| o.times));
    let mut empty = Message::default();
    println!("{}", empty.options.as_mut().is_none());
    println!("{:?}", empty);
}
