// A `static mut` of the program's own types, replaced once at run time, and an `Arc` given up for a
// reference that lasts.

use std::ptr::addr_of;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

trait Sink: Sync + Send {
    fn put(&self, text: &str) -> String;
}

struct Quiet;

impl Sink for Quiet {
    fn put(&self, _: &str) -> String {
        "nothing".to_string()
    }
}

struct Named(&'static str);

impl Sink for Named {
    fn put(&self, text: &str) -> String {
        format!("{} got {}", self.0, text)
    }
}

enum Kind {
    Global(&'static dyn Sink),
    Scoped(Arc<dyn Sink>),
}

struct Dispatch {
    kind: Kind,
}

impl Dispatch {
    fn put(&self, text: &str) -> String {
        match &self.kind {
            Kind::Global(sink) => sink.put(text),
            Kind::Scoped(sink) => format!("scoped: {}", sink.put(text)),
        }
    }
}

static SET: AtomicUsize = AtomicUsize::new(0);
static mut CURRENT: Dispatch = Dispatch { kind: Kind::Global(&Quiet) };

fn set(dispatch: Dispatch) -> bool {
    if SET.compare_exchange(0, 1, Ordering::SeqCst, Ordering::SeqCst).is_err() {
        return false;
    }
    let sink = match dispatch.kind {
        Kind::Global(sink) => sink,
        Kind::Scoped(sink) => unsafe { &*Arc::into_raw(sink) },
    };
    unsafe {
        CURRENT = Dispatch { kind: Kind::Global(sink) };
    }
    true
}

fn current() -> &'static Dispatch {
    unsafe { &*addr_of!(CURRENT) }
}

pub fn run() -> String {
    let mut out = String::new();
    out += &format!("{}\n", current().put("a"));
    let scoped = Dispatch { kind: Kind::Scoped(Arc::new(Named("printer"))) };
    out += &format!("{}\n", scoped.put("b"));
    out += &format!("{}\n", set(scoped));
    out += &format!("{}\n", current().put("c"));
    out += &format!("{}\n", set(Dispatch { kind: Kind::Global(&Quiet) }));
    out += &format!("{}\n", current().put("d"));
    out
}
