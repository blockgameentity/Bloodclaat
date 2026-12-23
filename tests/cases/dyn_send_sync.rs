// `Send` and `Sync` on a `dyn` of the program's trait change nothing about it.
trait Speak: Send {
    fn speak(&self) -> String;
}

struct Dog(u32);

impl Speak for Dog {
    fn speak(&self) -> String {
        format!("woof {}", self.0)
    }
}

fn all(list: &[Box<dyn Speak + Send + Sync>]) {
    for one in list {
        println!("{}", one.speak());
    }
}

fn one(x: &(dyn Speak + Sync)) -> String {
    x.speak()
}

fn main() {
    let list: Vec<Box<dyn Speak + Send + Sync>> = vec![Box::new(Dog(1)), Box::new(Dog(2))];
    all(&list);
    println!("{}", one(&Dog(3)));
}
