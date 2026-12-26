//! A type that keeps a value or a borrow of one and lends either, as hyper-util's own `Cow`.
use std::ops::Deref;

pub enum Held<'a, T> {
    Borrowed(&'a T),
    Owned(T),
}

impl<T> Deref for Held<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        match self {
            Held::Borrowed(t) => &*t,
            Held::Owned(t) => t,
        }
    }
}

#[derive(Debug)]
pub struct Settings {
    names: Vec<String>,
}

fn total(held: &Held<'_, Settings>) -> usize {
    held.names.len()
}

fn main() {
    let settings = Settings { names: vec!["a".to_string(), "b".to_string()] };
    let lent = Held::Borrowed(&settings);
    println!("{} {:?}", total(&lent), lent.names);
    let owned = Held::Owned(Settings { names: vec!["c".to_string()] });
    println!("{} {:?}", total(&owned), *owned);
}
