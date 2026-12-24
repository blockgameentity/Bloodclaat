// As `closure_as_trait`, with the closure given to a function that is generic over the trait.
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

fn twice<S: Sink>(sink: &mut S, at: u32) {
    sink.report(at);
    sink.report(at + 1);
}

fn main() {
    let mut seen = Seen { all: Vec::new() };
    twice(&mut seen, 4);
    let mut total = 0;
    let mut add = |at: u32| total += at;
    twice(&mut add, 2);
    twice(&mut add, 3);
    println!("{total} {:?}", seen.all);
}
