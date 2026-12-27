// What a holder of a `char` or a `u32` is compared by where no copy can stand for it: the impl of the other type
// is never run instead.
//@ gap: a generic call that would run a trait's impl for another type
//@ gap: optional
//@ gap: through
//@ gap: fields
pub trait Width { fn width() -> usize; }
impl Width for char { fn width() -> usize { 3 } }
impl Width for u32 { fn width() -> usize { 4 } }
pub struct Held<T: Width> { items: Vec<T> }
impl<T: Width> PartialEq for Held<T> {
    fn eq(&self, other: &Self) -> bool { self.items.len() * T::width() == other.items.len() * T::width() + T::width() - 3 }
}
#[derive(PartialEq)]
struct Two { a: Held<u32> }
fn held(n: u32) -> Held<u32> { Held { items: vec![n] } }
fn same<X: PartialEq>(a: &X, b: &X) -> bool { a == b }
fn optional() -> bool { Some(held(1)) == Some(held(2)) }
fn through() -> bool { same(&held(1), &held(2)) }
fn fields() -> bool { Two { a: held(1) } == Two { a: held(2) } }

fn main() {
    println!("{} {} {}", optional(), through(), fields());
}
