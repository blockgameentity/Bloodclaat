//! Where a `char` or a type spelled like another one would be shown or dispatched as that other
//! one, the translation says so. `char_method.rs` has the ways that are right.
//@ gap: a default method that formats its type parameter
//@ gap: a generic call that would run a trait's impl for another type
//@ gap: as dyn char_method_gap::Kind
//@ gap: to_string of

use std::fmt::Display;

struct C;

trait Show {
    fn given<T: Display>(&self, v: T) {
        println!("given {v}");
    }
    fn open(&self) {
        self.given('[');
    }
}

impl Show for C {}

trait Kind {
    fn kind(&self) -> &'static str;
}

impl Kind for char {
    fn kind(&self) -> &'static str {
        "a char"
    }
}

impl Kind for u32 {
    fn kind(&self) -> &'static str {
        "a number"
    }
}

fn kind<T: Kind>(v: T) {
    println!("{}", v.kind());
}

fn said() {
    kind(107u32);
}

fn boxed() {
    let one: Box<dyn Kind> = Box::new(121u32);
    println!("{}", one.kind());
}

fn text<T: ToString>(v: T) {
    println!("{}", v.to_string());
}

fn main() {
    C.given(']');
    C.open();
    said();
    boxed();
    text('x');
}
