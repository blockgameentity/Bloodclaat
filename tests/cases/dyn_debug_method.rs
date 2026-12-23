// `&dyn Debug` in the signature of a trait's method.
use std::fmt::{self, Debug, Write};

trait Visit {
    fn record_debug(&mut self, name: &str, value: &dyn Debug);
    fn record_u64(&mut self, name: &str, value: u64) {
        self.record_debug(name, &value)
    }
}

struct Line(String);

impl Visit for Line {
    fn record_debug(&mut self, name: &str, value: &dyn Debug) {
        write!(self.0, "{name}={value:?};").unwrap();
    }
}

fn record(line: &mut Line, value: fmt::Arguments<'_>) {
    line.record_debug("args", &value);
}

fn main() {
    let mut line = Line(String::new());
    line.record_u64("n", 4);
    line.record_debug("s", &"text");
    record(&mut line, format_args!("{}", 5));
    println!("{}", line.0);
}
