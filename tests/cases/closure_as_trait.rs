// A closure used as a value of a trait that a blanket impl gives every closure by calling it, as
// toml_parser's `ErrorSink`: what it writes through its captures is seen after the call.
trait Sink {
    fn report(&mut self, at: u32);
}

impl<F: FnMut(u32)> Sink for F {
    fn report(&mut self, at: u32) {
        (self)(at);
    }
}

struct Seen {
    all: Vec<u32>,
}

impl Sink for Seen {
    fn report(&mut self, at: u32) {
        self.all.push(at);
    }
}

fn decode(n: u32, error: &mut dyn Sink) {
    error.report(n);
    error.report(n + 1);
}

// As toml_parser's `Raw::decode_key`: the closure keeps the sink it was given and an offset.
fn key(start: u32, error: &mut dyn Sink) {
    let mut error = |at: u32| error.report(at + start);
    decode(1, &mut error);
    decode(5, &mut error);
    error.report(9);
}

fn main() {
    let mut seen = Seen { all: Vec::new() };
    key(100, &mut seen);
    key(200, &mut seen);
    println!("{:?}", seen.all);
    let mut total = 0;
    let mut add = |at: u32| total += at;
    decode(2, &mut add);
    decode(3, &mut add);
    println!("{total}");
    let mut list = Vec::new();
    let mut keep = |at: u32| list.push(at);
    decode(8, &mut keep);
    decode(1, &mut keep);
    println!("{list:?}");
    let mut plain = |at: u32| assert!(at > 0);
    decode(7, &mut plain);
    println!("done");
}
