// A `&dyn` of a counted `Arc` handed out of a method, as `tracing`'s `Dispatch::subscriber`.

use std::sync::{Arc, Weak};

trait Sink {
    fn name(&self) -> u32;
}

struct Plain(u32);

impl Sink for Plain {
    fn name(&self) -> u32 {
        self.0
    }
}

struct Watch(Weak<dyn Sink>);

enum Kind {
    Fixed(&'static dyn Sink),
    Held(Arc<dyn Sink>),
}

struct Holder {
    kind: Kind,
}

impl Holder {
    fn sink(&self) -> &dyn Sink {
        match &self.kind {
            Kind::Fixed(sink) => *sink,
            Kind::Held(sink) => sink.as_ref(),
        }
    }
}

pub fn run() -> String {
    let fixed = Holder { kind: Kind::Fixed(&Plain(1)) };
    let sink: Arc<dyn Sink> = Arc::new(Plain(2));
    let watch = Watch(Arc::downgrade(&sink));
    let held = Holder { kind: Kind::Held(sink) };
    let names = format!("{} {} {}", fixed.sink().name(), held.sink().name(), watch.0.strong_count());
    drop(held);
    format!("{names} {}", watch.0.upgrade().is_none())
}
