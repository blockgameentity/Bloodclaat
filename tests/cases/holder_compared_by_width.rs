// A generic holder's own `PartialEq`, which asks a trait that `char` and `u32` answer differently.
pub trait Width { fn width() -> usize; }
impl Width for char { fn width() -> usize { 3 } }
impl Width for u32 { fn width() -> usize { 4 } }
pub struct Held<T: Width> { items: Vec<T> }
impl<T: Width> PartialEq for Held<T> {
    fn eq(&self, other: &Self) -> bool { self.items.len() * T::width() == other.items.len() * T::width() + T::width() - 3 }
}
pub fn run() -> String {
    let a = Held { items: vec!['a', 'b'] };
    let b = Held { items: vec![1u32, 2] };
    let c = Held { items: vec![1u32, 2, 3] };
    format!("{} {} {} {} {}", a == a, b == b, b != b, &b == &c, a != Held { items: vec!['c'] })
}
