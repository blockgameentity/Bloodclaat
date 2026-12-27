//@ gap: a function that answers a copy of what it lends, used as a value
//! A function that lends a field, or where there is none a default instance that is made once, given as a function
//! pointer whose answer is a reference: the accessors of protobuf's `oneof` fields.
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::OnceLock;

#[derive(Debug, Default)]
struct Fields {
    names: Vec<String>,
    cached: AtomicUsize,
}

trait Message: Sized + 'static {
    fn default_instance() -> &'static Self;
}

impl Message for Fields {
    fn default_instance() -> &'static Fields {
        static INSTANCE: OnceLock<Fields> = OnceLock::new();
        INSTANCE.get_or_init(Fields::default)
    }
}

enum Kind {
    Number(f64),
    Fields(Fields),
}

struct Value {
    kind: Option<Kind>,
}

impl Value {
    fn fields(&self) -> &Fields {
        match self.kind {
            Some(Kind::Fields(ref v)) => v,
            _ => <Fields as Message>::default_instance(),
        }
    }
    fn number(&self) -> f64 {
        match self.kind {
            Some(Kind::Number(v)) => v,
            _ => 0.0,
        }
    }
}

struct Accessor<M, F> {
    name: &'static str,
    get: for<'a> fn(&'a M) -> &'a F,
}

fn accessor<M, F>(name: &'static str, get: for<'a> fn(&'a M) -> &'a F) -> Accessor<M, F> {
    Accessor { name, get }
}

fn main() {
    let a = accessor("fields", Value::fields);
    let full = Value { kind: Some(Kind::Fields(Fields { names: vec!["a".to_string()], cached: AtomicUsize::new(1) })) };
    let none = Value { kind: Some(Kind::Number(2.5)) };
    for v in [&full, &none, &none] {
        let f = (a.get)(v);
        f.cached.fetch_add(1, Ordering::Relaxed);
        println!("{} {} {} {}", a.name, f.names.len(), f.cached.load(Ordering::Relaxed), v.number());
    }
    println!("{:?}", full.fields());
}
