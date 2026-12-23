// A list of `&dyn` in a struct, and a generic type of a reference seen as `dyn`, hold copies, so
// that what holds them borrows nothing.
use std::fmt::{self, Display};

trait Value {
    fn record(&self) -> String;
}

struct Shown<T: Display>(T);

impl<T: Display> Value for Shown<T> {
    fn record(&self) -> String {
        format!("shown {}", self.0)
    }
}

impl Value for u64 {
    fn record(&self) -> String {
        format!("u64 {self}")
    }
}

enum Values<'a> {
    All(&'a [Option<&'a dyn Value>]),
}

struct Set<'a> {
    values: Values<'a>,
}

fn keep<'a>(values: &'a [Option<&'a dyn Value>]) -> Set<'a> {
    Set { values: Values::All(values) }
}

struct Event<'a> {
    set: &'a Set<'a>,
    name: &'static str,
}

fn event<'a>(set: &'a Set<'a>) -> Event<'a> {
    Event { set, name: "opened" }
}

fn show(e: &Event) {
    let Values::All(all) = e.set.values;
    for v in all {
        println!("{} {}", e.name, v.map_or(String::from("-"), |v| v.record()));
    }
}

fn main() {
    let name = String::from("mix");
    let count = 3u64;
    let values: [Option<&dyn Value>; 3] = [Some(&Shown(name.as_str())), None, Some(&count)];
    let set = keep(&values);
    show(&event(&set));
}
