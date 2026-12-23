// `fmt::Arguments` as a value: passed on, printed, written, and seen as `dyn`.
use std::fmt::{self, Write};

trait Value {
    fn record(&self) -> String;
}

impl Value for fmt::Arguments<'_> {
    fn record(&self) -> String {
        format!("args [{}]", self)
    }
}

impl Value for String {
    fn record(&self) -> String {
        format!("string [{}]", self)
    }
}

struct Point(u32, u32);

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.0, self.1)
    }
}

fn shout(level: u32, message: fmt::Arguments) {
    if level > 1 {
        println!("{}: {}", level, message);
    }
}

fn keep(args: fmt::Arguments<'_>) -> String {
    let mut out = String::new();
    out.write_fmt(args).unwrap();
    out.push('|');
    write!(out, "{:>12}{:?}", args, args).unwrap();
    out
}

fn through(args: fmt::Arguments) {
    shout(3, args);
}

fn record(value: &dyn Value) {
    println!("{}", value.record());
}

fn main() {
    let name = "a\"b".to_string();
    shout(1, format_args!("dropped {}", name));
    shout(2, format_args!("hello {name:>5} {}", Point(1, 2)));
    through(format_args!("plain"));
    println!("{}", keep(format_args!("{}+{}", 1, 2)));
    record(&format_args!("n = {}", 7));
    record(&name);
}
