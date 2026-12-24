use base::{debug, display, event, one};
use std::fmt;

struct Id(u32);

impl fmt::Display for Id {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if f.alternate() {
            write!(f, "identity {}", self.0)
        } else {
            write!(f, "id-{}", self.0)
        }
    }
}

#[derive(Debug)]
struct Point {
    x: i64,
    name: &'static str,
}

fn main() {
    let owned = String::from("x y");
    let point = Point { x: -4, name: "p" };
    let count = 12u64;
    event(&[("count", &count), ("id", &display(Id(3))), ("owned", &display(&owned)), ("word", &display("plain"))]);
    let sized = 5usize;
    event(&[("n", &display(12u64)), ("sized", &display(sized)), ("borrowed", &display(&owned))]);
    one(&display(Id(8)));
    one(&debug(Some(&point)));
    event(&[("point", &debug(&point)), ("quoted", &debug("q\"uoted")), ("list", &debug(vec![1u8, 2]))]);
}
