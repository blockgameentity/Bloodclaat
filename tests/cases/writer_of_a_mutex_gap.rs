//@ gap: impl MakeWriter for
use std::cell::Cell;
use std::sync::{Mutex, MutexGuard};

// As tracing-subscriber's: the default method calls the other on a type that is written as a handle,
// which does not say `W`, while the answer does.
trait MakeWriter<'a> {
    type Writer;
    fn make_writer(&'a self) -> Self::Writer;
    fn make_writer_for(&'a self, level: u32) -> Self::Writer {
        let _ = level;
        self.make_writer()
    }
}

struct Guarded<'a, W>(MutexGuard<'a, W>);

impl<'a, W: 'a> MakeWriter<'a> for Mutex<W> {
    type Writer = Guarded<'a, W>;
    fn make_writer(&'a self) -> Self::Writer {
        Guarded(self.lock().unwrap())
    }
}

struct Counter(Cell<u32>);

impl<'a> MakeWriter<'a> for Counter {
    type Writer = u32;
    fn make_writer(&'a self) -> u32 {
        self.0.set(self.0.get() + 1);
        self.0.get()
    }
}

pub fn run() -> String {
    let c = Counter(Cell::new(4));
    let m = Mutex::new(7u32);
    format!("{} {} {}", c.make_writer(), c.make_writer_for(2), m.make_writer_for(1).0)
}
