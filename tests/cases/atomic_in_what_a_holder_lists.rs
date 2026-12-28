// A type parameter given a struct with an atomic owns all it reaches, so a copy of what is lent of it is a value of its own.
use std::sync::atomic::{AtomicU32, Ordering};

#[derive(Debug)]
struct Sized2 {
    name: String,
    cached: AtomicU32,
}

#[derive(Debug)]
struct Field<T>(Option<Box<T>>);

impl<T> Field<T> {
    fn some(value: T) -> Field<T> {
        Field(Some(Box::new(value)))
    }

    fn as_ref(&self) -> Option<&T> {
        self.0.as_ref().map(|v| &**v)
    }

    fn iter(&self) -> std::option::IntoIter<&T> {
        self.as_ref().into_iter()
    }
}

impl<'a, T> IntoIterator for &'a Field<T> {
    type Item = &'a T;
    type IntoIter = std::option::IntoIter<&'a T>;

    fn into_iter(self) -> std::option::IntoIter<&'a T> {
        self.iter()
    }
}

fn main() {
    let full = Field::some(Sized2 { name: "a".to_string(), cached: AtomicU32::new(4) });
    let empty: Field<Sized2> = Field(None);
    for one in full.iter() {
        one.cached.store(9, Ordering::Relaxed);
        println!("{} {}", one.name, one.cached.load(Ordering::Relaxed));
    }
    for one in &full {
        println!("{} {}", one.name, one.cached.load(Ordering::Relaxed));
    }
    println!("{} {}", empty.iter().count(), full.iter().count());
}
