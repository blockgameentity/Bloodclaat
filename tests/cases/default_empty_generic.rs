// A derived `Default` of a generic struct whose fields are the same for every parameter: a marker, a
// zero-length array and an array of numbers.
use std::marker::PhantomData;

#[repr(C)]
#[derive(Default)]
struct Trailing<T>(PhantomData<T>, [T; 0]);

#[derive(Default)]
struct Head {
    len: u16,
    rest: Trailing<u8>,
}

#[derive(Default)]
struct Tagged<E>([u8; 4], PhantomData<E>);

fn zeroed<E: Default>() -> Tagged<E> {
    Default::default()
}

#[derive(Default)]
struct Little;

fn main() {
    let h = Head::default();
    let t: Trailing<i8> = Trailing::default();
    let _ = (h.rest, t);
    println!("{} {}", h.len, std::mem::size_of::<Head>());
    let a: Tagged<Little> = Tagged::default();
    let b: Tagged<u64> = zeroed();
    println!("{:?} {:?}", a.0, b.0);
}
