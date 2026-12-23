//! Trait methods with empty bodies that a macro writes for several types: nothing tells them apart,
//! also where a block holds several.
trait Marker {
    fn check()
    where
        Self: Sized;
}

trait Named {
    fn mark();
    fn other();
}

struct A;
struct B;

macro_rules! mark {
    ($($t:ident)*) => {$(
        impl Marker for $t {
            fn check() {}
        }
    )*};
}

macro_rules! named {
    ($($t:ident)*) => {$(
        impl Named for $t {
            fn mark() {}
            fn other() {}
        }
    )*};
}

mark!(A B);
named!(A B);

fn main() {
    A::check();
    B::check();
    A::mark();
    B::mark();
    A::other();
    B::other();
    println!("checked");
}
