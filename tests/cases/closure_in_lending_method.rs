// A closure in the implementation of a `&self` trait method that answers a plain value, as
// tracing-subscriber's `Layered::register_callsite`.
#[derive(Debug, Clone, PartialEq)]
enum Kind {
    Never,
    Always,
}

#[derive(Debug, Clone, PartialEq)]
struct Interest(Kind);

trait Register {
    fn register(&self, n: u32) -> Interest;
}

struct Fixed(u32);

fn pick(first: bool, inner: impl FnOnce() -> Interest) -> Interest {
    if first {
        Interest(Kind::Never)
    } else {
        inner()
    }
}

impl Register for Fixed {
    fn register(&self, n: u32) -> Interest {
        pick(n > self.0, || Interest(Kind::Always))
    }
}

fn main() {
    let f = Fixed(3);
    println!("{:?} {:?}", f.register(1), f.register(9));
}
