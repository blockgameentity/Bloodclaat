//! A text seen as a `dyn` of a trait that a blanket impl gives every visitor, as serde's
//! `invalid_value(.., &"variant index 0 <= i < 3")`.
use std::fmt;

trait Expected {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result;
}

trait Visitor {
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result;
}

impl<T: Visitor> Expected for T {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        self.expecting(f)
    }
}

impl Expected for &str {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(self)
    }
}

impl fmt::Display for dyn Expected + '_ {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        Expected::fmt(self, f)
    }
}

struct Point;

impl Visitor for Point {
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a point")
    }
}

fn invalid(exp: &dyn Expected) -> String {
    format!("invalid value, expected {exp}")
}

fn main() {
    println!("{}", invalid(&Point));
    println!("{}", invalid(&"variant index 0 <= i < 3"));
    let named: &str = "a name";
    println!("{}", invalid(&named));
}
