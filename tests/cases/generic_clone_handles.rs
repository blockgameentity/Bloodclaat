// A derived `Clone` of a generic enum of handles counts them, as `tracing`'s `Kind<T>`.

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

#[derive(Clone)]
enum Kind<T> {
    Fixed(u32),
    Held(T),
}

#[derive(Clone)]
struct Holder {
    kind: Kind<Arc<dyn Sink>>,
}

/// `as_ref` of the `Arc`, which reads what it holds.
fn lent(holder: &Holder) -> u32 {
    match &holder.kind {
        Kind::Fixed(n) => *n,
        Kind::Held(sink) => sink.as_ref().name(),
    }
}

fn name(holder: &Holder) -> u32 {
    match &holder.kind {
        Kind::Fixed(n) => *n,
        Kind::Held(sink) => sink.name(),
    }
}

pub fn run() -> String {
    let fixed = Holder { kind: Kind::Fixed(1) };
    let sink: Arc<dyn Sink> = Arc::new(Plain(2));
    let watch = Watch(Arc::downgrade(&sink));
    let held = Holder { kind: Kind::Held(sink) };
    let other = held.clone();
    let both = format!("{} {} {} {}", name(&fixed.clone()), name(&other), lent(&held), watch.0.strong_count());
    drop(held);
    let one = watch.0.strong_count();
    drop(other);
    format!("{both} {one} {}", watch.0.upgrade().is_none())
}
