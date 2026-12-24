// A literal of a struct whose type parameter only a `PhantomData` says, as serde's
// `FlatMapDeserializer`: its value is made before anything tells the parameter.
use std::marker::PhantomData;

trait Kind {
    fn kind() -> &'static str;
}

struct Small;

impl Kind for Small {
    fn kind() -> &'static str {
        "small"
    }
}

struct Tagged<T> {
    count: u64,
    kind: PhantomData<T>,
}

fn show<T: Kind>(t: Tagged<T>) {
    println!("{} {}", T::kind(), t.count);
}

fn show_small(t: Tagged<Small>) {
    println!("small only {}", t.count);
}

fn main() {
    let a: Tagged<Small> = Tagged { count: 1, kind: PhantomData };
    show(a);
    show_small(Tagged { count: 2, kind: PhantomData });
    let b = Tagged { count: 3, kind: PhantomData };
    show_small(b);
}
