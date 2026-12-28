//! `Deref` to a `dyn` that one arm holds as one and another as a value of a type of its own, as protobuf's `MessageRef`: the
//! enum a `dyn` is in Blood is made around the second. A method of the same form beside it.
use std::fmt::Debug;
use std::ops::Deref;

trait Message: Debug + 'static {
    fn name(&self) -> String;
    fn size(&self) -> usize {
        self.name().len()
    }
}

#[derive(Clone, Debug)]
struct Plain(String);

#[derive(Clone, Debug, Default)]
struct Dynamic {
    fields: Vec<u32>,
}

impl Message for Plain {
    fn name(&self) -> String {
        self.0.clone()
    }
}

impl Message for Dynamic {
    fn name(&self) -> String {
        format!("dynamic of {}", self.fields.len())
    }
    fn size(&self) -> usize {
        self.fields.len()
    }
}

#[derive(Clone, Debug)]
enum Held<'a> {
    Message(&'a dyn Message),
    Empty(Dynamic),
}

#[derive(Clone, Debug)]
struct MessageRef<'a> {
    imp: Held<'a>,
}

impl<'a> Deref for MessageRef<'a> {
    type Target = dyn Message;

    fn deref(&self) -> &dyn Message {
        match &self.imp {
            Held::Message(m) => *m,
            Held::Empty(e) => e,
        }
    }
}

impl<'a> Held<'a> {
    fn message(&self) -> &dyn Message {
        match self {
            Held::Message(m) => *m,
            Held::Empty(e) => e,
        }
    }
}

fn told(m: &dyn Message) -> String {
    format!("{} {}", m.name(), m.size())
}

fn main() {
    let plain = Plain("plain".to_string());
    let refs = [MessageRef { imp: Held::Message(&plain) }, MessageRef { imp: Held::Empty(Dynamic { fields: vec![1, 2] }) }];
    for r in &refs {
        println!("{} {}", r.name(), r.size());
        println!("{}", told(&**r));
        println!("{} {:?}", told(r.imp.message()), r.imp.message());
    }
}
