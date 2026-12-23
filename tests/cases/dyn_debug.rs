// `&dyn Debug` and `&dyn Display` hold the value, and write it as the reader asks.
use std::fmt::{self, Debug, Display, Write};

#[derive(Debug)]
struct Point {
    x: i64,
    label: &'static str,
}

struct Shown(u32);

impl Display for Shown {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "<{}>", self.0)
    }
}

struct Sink(String);

impl Sink {
    fn record(&mut self, name: &str, value: &dyn Debug) {
        write!(self.0, "{name}={value:?};").unwrap();
    }
    fn pretty(&mut self, value: &dyn Debug) {
        write!(self.0, "{value:#?};").unwrap();
    }
}

fn show(all: &[&dyn Display]) {
    for one in all {
        println!("{one} [{one:>6}]");
    }
}

fn main() {
    let mut sink = Sink(String::new());
    sink.record("n", &7u64);
    sink.record("i", &-3i32);
    sink.record("b", &true);
    sink.record("s", &"text");
    sink.record("o", &String::from("owned"));
    sink.record("f", &1.5f64);
    sink.record("p", &Point { x: 4, label: "a" });
    sink.record("v", &vec![1u32, 2]);
    sink.record("none", &None::<u8>);
    sink.pretty(&Point { x: 5, label: "b" });
    sink.record("args", &format_args!("{}-{}", 1, 2));
    println!("{}", sink.0);
    show(&[&Shown(9), &12u64, &"word"]);
}
