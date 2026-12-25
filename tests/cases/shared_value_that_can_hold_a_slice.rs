// A shared error whose kind may hold a slice, made from a number as often as from the slice.
use std::sync::{Arc, Mutex};

enum Kind {
    Parse(Why),
}

// As jiff's parse error: the list is one enum further down.
enum Why {
    Choice(&'static [&'static [u8]]),
    Code(u64),
}

struct Inner {
    kind: Kind,
    cause: Option<Failure>,
}

#[derive(Clone)]
struct Failure {
    inner: Arc<Mutex<Inner>>,
}

fn make(kind: Kind) -> Failure {
    Failure { inner: Arc::new(Mutex::new(Inner { kind, cause: None })) }
}

fn code(n: u64) -> Failure {
    make(Kind::Parse(Why::Code(n)))
}

fn choice(of: &'static [&'static [u8]]) -> Failure {
    make(Kind::Parse(Why::Choice(of)))
}

fn caused(kind: Kind, by: Failure) -> Failure {
    Failure { inner: Arc::new(Mutex::new(Inner { kind, cause: Some(by) })) }
}

fn shown(f: &Failure) -> String {
    let inner = f.inner.lock().unwrap();
    let Kind::Parse(why) = &inner.kind;
    let own = match why {
        Why::Choice(of) => format!("choice {} of {}", of[0].len(), of.len()),
        Why::Code(n) => format!("code {n}"),
    };
    match &inner.cause {
        Some(by) => format!("{own} after {}", shown(by)),
        None => own,
    }
}

fn run() -> String {
    let first = code(7);
    let second = caused(Kind::Parse(Why::Choice(&[b"xyz", b"abc"])), first.clone());
    let third = caused(Kind::Parse(Why::Code(9)), second.clone());
    let last = choice(&[b"ab"]);
    format!("{}; {}; {}", shown(&first), shown(&third), shown(&last))
}

fn main() {
    println!("{}", run());
}
