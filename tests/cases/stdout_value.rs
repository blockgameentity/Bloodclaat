// `io::stdout` and `io::stderr` held as values of a function pointer type, as the writer a
// tracing-subscriber layer is made with.
use std::io::{self, Write};

struct Sink {
    make: fn() -> io::Stdout,
}

impl Sink {
    fn say(&self, text: &str) {
        let mut out = (self.make)();
        out.write_all(text.as_bytes()).unwrap();
    }
}

fn main() {
    let s = Sink { make: io::stdout };
    s.say("one\n");
    s.say("two\n");
}
