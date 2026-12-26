// A `static` holds a `dyn` whose implementer keeps a function, named only as its type parameter.
use std::sync::{Arc, Mutex};

trait Subscriber: Send + Sync {
    fn event(&self, n: u64) -> u64;
}

fn double(n: u64) -> u64 {
    n * 2
}

trait Make {
    fn make(&self, n: u64) -> u64;
}

impl<F: Fn(u64) -> u64> Make for F {
    fn make(&self, n: u64) -> u64 {
        self(n)
    }
}

struct Layer<W> {
    make_writer: W,
    base: u64,
}

impl<W: Make + Send + Sync> Subscriber for Layer<W> {
    fn event(&self, n: u64) -> u64 {
        self.make_writer.make(n) + self.base
    }
}

static GLOBAL: Mutex<Option<Arc<dyn Subscriber>>> = Mutex::new(None);

fn set(base: u64) {
    let layer: Layer<fn(u64) -> u64> = Layer { make_writer: double, base };
    *GLOBAL.lock().unwrap() = Some(Arc::new(layer));
}

fn event(n: u64) -> Option<u64> {
    GLOBAL.lock().unwrap().as_ref().map(|s| s.event(n))
}

pub fn run() -> String {
    let before = event(1);
    set(5);
    let after = event(4);
    format!("{before:?} {after:?}")
}
