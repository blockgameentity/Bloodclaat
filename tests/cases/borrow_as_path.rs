//! `Borrow::borrow` passed as a function, as `map_or(&[], Borrow::borrow)` reads a name that may be
//! kept owned or borrowed, in a function written over which of the two it is.

use std::borrow::Borrow;

struct Entry<N> {
    name: Option<N>,
}

fn show(name: &[u8]) -> String {
    format!("{name:?}")
}

fn name_of<N: Borrow<[u8]>>(e: &Entry<N>) -> String {
    show(e.name.as_ref().map_or(&[], Borrow::borrow))
}

fn lengths<N: Borrow<str>>(names: &[N]) -> Vec<usize> {
    names.iter().map(Borrow::borrow).map(str::len).collect()
}

fn main() {
    let borrowed: Vec<Entry<&[u8]>> = vec![Entry { name: Some(b"two") }, Entry { name: None }];
    for e in &borrowed {
        println!("{}", name_of(e));
    }
    println!("{:?}", lengths(&[String::from("alpha"), String::from("beta")]));
    println!("{:?}", lengths(&["gamma", "pi"]));
}
