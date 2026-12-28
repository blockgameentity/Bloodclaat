// A wrapper of a `MaybeUninit` that always holds a value lends it, as yoke's `KindaSortaDangling`.
use std::mem::MaybeUninit;
use std::ops::Deref;
struct Held<T: 'static> { value: MaybeUninit<T> }
impl<T: 'static> Held<T> {
    const fn new(value: T) -> Self { Held { value: MaybeUninit::new(value) } }
    fn into_inner(self) -> T { unsafe { self.value.assume_init() } }
}
impl<T: 'static> Deref for Held<T> { type Target = T; fn deref(&self) -> &T { unsafe { self.value.assume_init_ref() } } }

fn main() {
    let list = Held::new(vec![1, 2]);
    println!("{}", list.len());
    println!("{:?}", list.into_inner());
    println!("{}", Held::new(String::from("text")).to_uppercase());
    println!("{}", *Held::new(7u8) + 1);
}
