// A program and the library of its package share a name and a module, and the program has one of its own.
use program_of_its_package::{SEEN, count, walk};
use std::sync::atomic::Ordering;

mod args;
mod words;

fn main() {
    for text in args::all() {
        let own = words::Words::of(text);
        let theirs = program_of_its_package::words::Words::of(text);
        println!("{} {:?} {}", count(text), own, own.0 == theirs.0);
    }
    println!("{} {}", walk::far(4), SEEN.load(Ordering::Relaxed));
}
