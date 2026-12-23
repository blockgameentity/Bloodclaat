// A value of a parameter's type turned into `dyn`: the function is copied for each type.
use std::fmt::Debug;

trait Speak {
    fn speak(&self) -> String;
}

struct Dog(u32);
struct Cat;

impl Speak for Dog {
    fn speak(&self) -> String {
        format!("woof {}", self.0)
    }
}

impl Speak for Cat {
    fn speak(&self) -> String {
        "meow".to_string()
    }
}

fn boxed<S: Speak + 'static>(s: S) -> Box<dyn Speak> {
    Box::new(s)
}

fn twice<S: Speak + 'static>(s: S, all: &mut Vec<Box<dyn Speak>>) {
    all.push(boxed(s));
}

fn show<T: Debug>(value: T) -> String {
    let as_debug: &dyn Debug = &value;
    format!("{as_debug:?}")
}

fn main() {
    let mut all = Vec::new();
    twice(Dog(1), &mut all);
    twice(Cat, &mut all);
    twice(Dog(2), &mut all);
    for one in &all {
        println!("{}", one.speak());
    }
    println!("{} {} {}", show(3u8), show("a"), show(vec![Some(1.5f64)]));
}
