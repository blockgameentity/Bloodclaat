// Blood holds a `char` as a number: generic code that formats one is copied for it, directly,
// through another generic function, inside containers and from a generic type's method.
use std::fmt::{Debug, Display};

struct Holder<T>(T);

impl<T: Display> Holder<T> {
    fn show(&self) {
        println!("held {}", self.0);
    }
}

fn show<K: Display>(k: K) {
    println!("{k}");
}

fn dbg<K: Debug>(k: &K) {
    println!("{:?}", k);
}

fn outer<K: Display>(k: K) {
    show(k);
}

fn main() {
    show('a');
    show(97u32);
    dbg(&'b');
    outer('d');
    dbg(&vec!['e']);
    dbg(&Some('f'));
    Holder('g').show();
    Holder(98u32).show();
}
