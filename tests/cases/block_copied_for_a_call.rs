// A method of a generic impl hands the block's parameter to a function that is copied per type: as
// it is written the block has no name to give it, so it is written once for each type. A block beside
// it that only calls what the bound gives stays as it is.
use std::any::Any;

trait Describe {
    fn describe(&self) -> String;
}

trait Shown {
    fn shown(&self) -> String;
}

struct Wrap<T> {
    value: T,
}

fn kind<T: Any>(value: &T) -> &'static str {
    match (value as &dyn Any).downcast_ref::<u32>() {
        Some(_) => "number",
        None => "other",
    }
}

impl<T: Any + std::fmt::Debug> Describe for Wrap<T> {
    fn describe(&self) -> String {
        format!("{} {:?}", kind(&self.value), self.value)
    }
}

impl<T: std::fmt::Debug> Shown for Wrap<T> {
    fn shown(&self) -> String {
        format!("[{:?}]", self.value)
    }
}

fn through<D: Describe>(d: &D) -> String {
    d.describe()
}

fn main() {
    let a = Wrap { value: 3u32 };
    let b = Wrap { value: "x" };
    println!("{}", a.describe());
    println!("{}", through(&b));
    println!("{} {}", a.shown(), b.shown());
}
