// An impl for a generic struct whose method needs the type it is given is written once for each
// type, so a call through a bound finds it as a direct one does.
use std::any::Any;

trait Describe {
    fn describe(&self) -> String;
}

struct Wrap<T> {
    value: T,
}

impl<T: Any + std::fmt::Debug> Describe for Wrap<T> {
    fn describe(&self) -> String {
        match (&self.value as &dyn Any).downcast_ref::<u32>() {
            Some(n) => format!("number {n}"),
            None => format!("other {:?}", self.value),
        }
    }
}

fn through<D: Describe>(d: &D) -> String {
    d.describe()
}

fn main() {
    let a = Wrap { value: 3u32 };
    let b = Wrap { value: "x" };
    println!("{}", a.describe());
    println!("{}", through(&a));
    println!("{}", b.describe());
    println!("{}", through(&b));
}
