//! An `Option` of a reference held as an iterator of its own type, and a type of the program walked by it: the
//! `iter` of protobuf's `MessageField`.
use std::option;
use std::sync::atomic::{AtomicUsize, Ordering};
static SEEN: AtomicUsize = AtomicUsize::new(0);
#[derive(Debug, Clone, PartialEq)]
struct Item { n: u32, name: String }
struct Field<T>(Option<Box<T>>);
impl<T> Field<T> {
    fn as_ref(&self) -> Option<&T> { self.0.as_ref().map(|v| &**v) }
    fn iter(&self) -> option::IntoIter<&T> { self.as_ref().into_iter() }
}
impl<'a, T> IntoIterator for &'a Field<T> {
    type Item = &'a T;
    type IntoIter = option::IntoIter<&'a T>;
    fn into_iter(self) -> option::IntoIter<&'a T> { self.iter() }
}
fn main() {
    let f = Field(Some(Box::new(Item { n: 3, name: "x".to_string() })));
    let e: Field<Item> = Field(None);
    for v in f.iter() { SEEN.fetch_add(v.n as usize, Ordering::Relaxed); println!("{} {}", v.n, v.name); }
    for v in &f { println!("{v:?}"); }
    println!("{} {}", e.iter().count(), f.iter().map(|v| v.n).sum::<u32>());
    println!("{}", SEEN.load(Ordering::Relaxed));
}
