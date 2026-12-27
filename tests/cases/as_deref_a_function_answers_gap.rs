//@ gap: whose list a function answers
// `as_deref` answered from a function, over a type whose `Deref` asks another function for its list.
use std::ops::Deref;

struct Name(Vec<u8>);

impl Name {
    fn bytes(&self) -> &[u8] {
        if self.0.len() > 1 { &self.0[1..] } else { &self.0 }
    }
}

impl Deref for Name {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        self.bytes()
    }
}

struct State {
    name: Option<Name>,
}

impl State {
    fn name(&self) -> Option<&[u8]> {
        self.name.as_deref()
    }
}

fn main() {
    println!("{:?}", State { name: Some(Name(vec![1])) }.name());
}
