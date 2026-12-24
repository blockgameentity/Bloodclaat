pub trait Sink {
    fn put<T: Show>(&mut self, value: T);
}

pub trait Show {
    fn show(&self) -> String;
}

impl Show for u8 {
    fn show(&self) -> String {
        format!("byte {self}")
    }
}

impl Show for u32 {
    fn show(&self) -> String {
        format!("word {self}")
    }
}

pub trait Source {
    type Item: Show;
    fn pull<S: Sink>(&self, into: &mut S) -> Option<Self::Item>;
}

pub struct Log {
    pub lines: Vec<String>,
}

impl Sink for Log {
    fn put<T: Show>(&mut self, value: T) {
        self.lines.push(value.show());
    }
}

pub struct Count {
    pub seen: u32,
}

impl Sink for Count {
    fn put<T: Show>(&mut self, value: T) {
        self.seen += value.show().len() as u32;
    }
}

/// Calls a generic method through a bound on its own parameter.
pub fn both<S: Sink>(sink: &mut S, a: u8) {
    sink.put(a);
    sink.put(a as u32 + 1);
}

/// Hands its parameter to a function that needs it.
pub fn twice<S: Sink>(sink: &mut S, a: u8) {
    both(sink, a);
    both(sink, a.wrapping_mul(2));
}

pub fn drain<P: Source, S: Sink>(from: &P, into: &mut S) -> Option<P::Item> {
    from.pull(into)
}

/// Takes a generic function as a value, with its own parameter.
pub fn chosen<S: Sink>(sink: &mut S, a: u8) {
    let run: fn(&mut S, u8) = if a > 9 { twice::<S> } else { both::<S> };
    run(sink, a);
}

pub struct Feeder<S> {
    pub sink: S,
}

impl<S: Sink> Feeder<S> {
    pub fn feed<T: Show>(&mut self, value: T) {
        self.sink.put(value);
    }
}
