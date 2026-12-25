//! A trait with a generic method over several kinds of text, each of which is a `str` in Blood.

use rustix::path::arg::{Arg, Component};

fn main() {
    let owned = String::from("abc");
    println!("{} {}", rustix::measured("ab"), rustix::measured(&owned));
    println!("{}", rustix::measured(owned));
    println!("{} {}", Component(String::from("four")).length(), rustix::measured(Component(String::from("x"))));
}
