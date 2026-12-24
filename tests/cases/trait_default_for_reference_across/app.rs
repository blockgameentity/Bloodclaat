use base::Source;
use std::fmt::Write;

pub fn run() -> String {
    let mut out = String::new();
    let list: &[u8] = &[1, 2, 3];
    writeln!(out, "{} {} {}", list.size(), list.twice(), list.more(1)).unwrap();
    let text: &str = "ab";
    writeln!(out, "{} {} {}", text.size(), text.twice(), text.more(1)).unwrap();
    out
}
