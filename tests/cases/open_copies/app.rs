use std::marker::PhantomData;

trait Visitor {
    fn see(&mut self, x: u64);
}

struct Count(u64);

impl Visitor for Count {
    fn see(&mut self, x: u64) {
        self.0 += x;
    }
}

trait Visit {
    fn visit<V: Visitor>(&self, v: &mut V);
}

trait Tag {
    fn factor() -> u64;
    fn scale(&self, x: u64) -> u64;
}

#[derive(Clone, Copy)]
struct Twice;

impl Tag for Twice {
    fn factor() -> u64 {
        2
    }
    fn scale(&self, x: u64) -> u64 {
        x * 2
    }
}

struct Wrap<O> {
    x: u64,
    tag: O,
}

impl<O: Tag> Visit for Wrap<O> {
    fn visit<V: Visitor>(&self, v: &mut V) {
        v.see(self.tag.scale(self.x));
    }
}

/// Calls a generic method through a bound, so it is copied for its type.
fn walk<T: Visit>(t: &T) -> u64 {
    let mut c = Count(0);
    t.visit(&mut c);
    c.0
}

trait Walkable: Visit + Sized {
    fn total(&self) -> u64 {
        walk(self)
    }
}

impl<O: Tag> Walkable for Wrap<O> {}

fn through<O: Tag>(tag: O) -> u64 {
    let w = Wrap { x: 5, tag };
    walk(&w) + w.total()
}

pub fn run() -> String {
    let w = Wrap { x: 21, tag: Twice };
    format!("{} {} {}", walk(&w), w.total(), through(Twice))
}
