//! Methods of the program's own that are called `clone` and `copy`: of a trait, through a `dyn`, and of a
//! type that is not `Clone`. Blood keeps the names for its own.
pub trait Factory {
    fn clone(&self, message: &str) -> String;
    fn copy(&self) -> u32;
}

pub struct Twice(u32);

impl Factory for Twice {
    fn clone(&self, message: &str) -> String {
        format!("{message}{message}{}", self.0)
    }
    fn copy(&self) -> u32 {
        self.0 * 2
    }
}

pub struct Shout;

impl Factory for Shout {
    fn clone(&self, message: &str) -> String {
        message.to_uppercase()
    }
    fn copy(&self) -> u32 {
        1
    }
}

pub struct Connected {
    name: String,
    tries: u32,
}

impl Connected {
    fn clone(&self) -> Connected {
        Connected { name: self.name.clone(), tries: self.tries + 1 }
    }
}

#[derive(Clone)]
struct Held {
    clone: u32,
    name: String,
}

fn through<F: Factory>(f: &F) -> String {
    f.clone("ab")
}

fn main() {
    let all: Vec<Box<dyn Factory>> = vec![Box::new(Twice(3)), Box::new(Shout)];
    for f in &all {
        println!("{} {}", f.as_ref().clone("xy"), f.copy());
    }
    println!("{} {}", through(&Twice(4)), through(&Shout));
    let first = Connected { name: "a".to_string(), tries: 0 };
    let next = first.clone().clone();
    println!("{} {} {}", first.tries, next.name, next.tries);
    let clone = Held { clone: 5, name: "h".to_string() };
    let other = clone.clone();
    println!("{} {}", clone.clone + other.clone, other.name);
}
