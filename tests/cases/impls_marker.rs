//! Trait methods with empty bodies that a macro writes for several types: nothing tells them apart.
trait Marker {
    fn check()
    where
        Self: Sized;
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

mark!(A B);

fn main() {
    A::check();
    B::check();
    println!("checked");
}
