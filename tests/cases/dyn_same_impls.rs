// `String` and `str`, and `usize` and `u64`, are one type to Blood: where their implementations
// do the same, one is written and a `dyn` of either holds it.
use std::fmt::Write;

trait Visit {
    fn record_str(&mut self, value: &str);
    fn record_u64(&mut self, value: u64);
}

struct Line(String);

impl Visit for Line {
    fn record_str(&mut self, value: &str) {
        write!(self.0, "s:{value};").unwrap();
    }
    fn record_u64(&mut self, value: u64) {
        write!(self.0, "u:{value};").unwrap();
    }
}

trait Value {
    fn record(&self, visitor: &mut Line);
}

impl Value for str {
    fn record(&self, visitor: &mut Line) {
        visitor.record_str(self)
    }
}

impl Value for String {
    fn record(&self, visitor: &mut Line) {
        visitor.record_str(self.as_str())
    }
}

impl Value for u64 {
    fn record(&self, visitor: &mut Line) {
        visitor.record_u64(*self)
    }
}

impl Value for usize {
    fn record(&self, visitor: &mut Line) {
        visitor.record_u64(*self as u64)
    }
}

fn caller() -> String {
    String::from("here")
}

fn main() {
    let owned = String::from("owned");
    let count: usize = 32;
    let values: [&dyn Value; 4] = [&owned, &caller(), &count, &7u64];
    let mut line = Line(String::new());
    for v in values {
        v.record(&mut line);
    }
    println!("{}", line.0);
}
