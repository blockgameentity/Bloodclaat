//! A trait with a generic method over several kinds of text, each of which is a `str` in Blood.

use rustix::path::arg::{Arg, Component};

fn main() {
    let owned = String::from("abc");
    println!("{} {}", rustix::measured("ab"), rustix::measured(&owned));
    println!("{} {}", rustix::asked("ab", 10), rustix::asked(&owned, 20));
    println!("{}", rustix::asked(std::ffi::OsStr::new("inner"), 30));
    println!("{}", rustix::asked(std::ffi::OsString::from("outer!"), 40));
    println!("{}", rustix::measured(owned));
    println!("{}", rustix::asked(Component(String::from("part")), 50));
    println!("{} {}", Component(String::from("four")).length(), rustix::measured(Component(String::from("x"))));
}
