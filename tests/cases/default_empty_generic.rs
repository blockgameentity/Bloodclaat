// A derived `Default` of a generic struct that holds nothing: a zero-length array and a marker.
use std::marker::PhantomData;

#[repr(C)]
#[derive(Default)]
struct Trailing<T>(PhantomData<T>, [T; 0]);

#[derive(Default)]
struct Head {
    len: u16,
    rest: Trailing<u8>,
}

fn main() {
    let h = Head::default();
    let t: Trailing<i8> = Trailing::default();
    let _ = (h.rest, t);
    println!("{} {}", h.len, std::mem::size_of::<Head>());
}
