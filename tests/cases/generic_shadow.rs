//! A default method with a type parameter named like one of the implementation's.
use std::fmt::Display;

pub trait Label {
    fn id(&self) -> u32;
    fn tagged<T: Display + Clone>(&self, tag: T) -> String {
        let again: T = tag.clone();
        format!("{}:{}:{}", self.id(), tag, again)
    }
}

pub struct Held<T> {
    pub value: T,
    pub id: u32,
}

impl<T: Copy> Label for Held<T> {
    fn id(&self) -> u32 {
        self.id
    }
}

pub fn run() -> String {
    let a = Held { value: 1u8, id: 4 };
    let b = Held { value: true, id: 9 };
    format!("{} {} {} {}", a.tagged("x"), b.tagged(77u64), a.value, b.value)
}
