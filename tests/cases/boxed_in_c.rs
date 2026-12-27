//@ gap: its field `inner` is a `Box`
//! C finds a pointer where a `repr(C)` struct has a `Box`: the value is not put there in its place.
#[repr(C)]
pub struct Inner { x: u32, y: u32 }
#[repr(C)]
pub struct Outer { a: u32, inner: Box<Inner>, b: u32 }
fn main() {
    let p = Box::into_raw(Box::new(Outer { a: 1, inner: Box::new(Inner { x: 2, y: 3 }), b: 4 }));
    unsafe {
        (*p).inner.y += 5;
        (*p).b += 1;
        let words = p as *const u32;
        println!("{} {}", *words, *words.add(4));
        let held = *(p as *const *const Inner).add(1);
        println!("{} {} {}", (*held).x, (*held).y, std::mem::size_of::<Outer>());
        println!("{}", (*p).inner.y);
        drop(Box::from_raw(p));
    }
}
