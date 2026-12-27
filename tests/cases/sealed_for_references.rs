// A trait with nothing in it, implemented for `&T` and `Box<T>` and asked of a cart that is `&()`, as yoke's `Sealed`.
mod private {
    pub trait Sealed {}
}
use private::Sealed;

impl<'a, T> Sealed for &'a T {}
impl<T> Sealed for Box<T> {}

struct Kept<C: Sealed> {
    inner: Option<C>,
}

impl<C: Sealed> Kept<C> {
    fn from_cart(c: C) -> Self {
        Kept { inner: Some(c) }
    }
    fn none() -> Self {
        Kept { inner: None }
    }
}

struct Yoke<Y, C> {
    value: Y,
    cart: C,
}

impl<Y, C: Sealed> Yoke<Y, Option<C>> {
    fn convert(self) -> Yoke<Y, Kept<C>> {
        match self.cart {
            Some(cart) => Yoke { value: self.value, cart: Kept::from_cart(cart) },
            None => Yoke { value: self.value, cart: Kept::none() },
        }
    }
}

fn main() {
    let a: Yoke<u32, Option<&'static ()>> = Yoke { value: 1, cart: None };
    let b: Yoke<String, Option<&'static ()>> = Yoke { value: "x".into(), cart: Some(&()) };
    let (a, b) = (a.convert(), b.convert());
    println!("{} {}", a.value, a.cart.inner.is_none());
    println!("{} {}", b.value, b.cart.inner.is_some());
}
