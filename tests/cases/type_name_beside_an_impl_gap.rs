//! The name of a type given to a method whose trait writes one that never reads it, while an impl has its own that does.
//@ gap: call to core::any::type_name
struct Quiet;
struct Loud;

trait Say {
    fn say(&self, _name: &str, n: u32) -> String {
        format!("{n}")
    }
}

impl Say for Quiet {}

impl Say for Loud {
    fn say(&self, name: &str, n: u32) -> String {
        format!("{name} {n}")
    }
}

fn told(s: &dyn Say, n: u32) -> String {
    s.say(std::any::type_name::<Loud>(), n)
}

fn asked<S: Say>(s: &S, n: u32) -> String {
    s.say(std::any::type_name::<S>(), n)
}

fn main() {
    if std::env::args().count() > 5 {
        println!("{} {}", told(&Loud, 1), asked(&Loud, 2));
        println!("{} {}", told(&Quiet, 1), asked(&Quiet, 2));
    }
    println!("done");
}
