// A struct that holds a reference and its own data, given by value to a trait's method.
#[derive(Clone)]
struct Store {
    names: Vec<String>,
}

struct Context<'a, S> {
    store: Option<&'a S>,
    path: Vec<u64>,
}

impl<'a, S> Clone for Context<'a, S> {
    fn clone(&self) -> Self {
        Context { store: self.store, path: self.path.clone() }
    }
}

trait Layer<S> {
    fn on_event(&self, id: u64, ctx: Context<'_, S>) -> String;
}

struct Printer {
    tag: u64,
}


impl Layer<Store> for Printer {
    fn on_event(&self, id: u64, ctx: Context<'_, Store>) -> String {
        let found = ctx.store.is_some();
        format!("{}: {id} {found} at {:?}\n", self.tag, ctx.path)
    }
}

struct Both<A, B> {
    a: A,
    b: B,
}

impl<S, A: Layer<S>, B: Layer<S>> Layer<S> for Both<A, B> {
    fn on_event(&self, id: u64, ctx: Context<'_, S>) -> String {
        let first = self.a.on_event(id, ctx.clone());
        first + &self.b.on_event(id + 1, ctx)
    }
}

impl<S, L: Layer<S>> Layer<S> for Option<L> {
    fn on_event(&self, id: u64, ctx: Context<'_, S>) -> String {
        match self {
            Some(inner) => inner.on_event(id, ctx),
            None => String::new(),
        }
    }
}

fn send<L: Layer<Store>>(layer: &L, store: &Store) -> String {
    let ctx = Context { store: Some(store), path: vec![1, 2] };
    layer.on_event(10, ctx)
}

fn main() {
    let store = Store { names: vec!["a".to_string(), "b".to_string()] };
    let layers = Both { a: Some(Printer { tag: 1 }), b: Printer { tag: 2 } };
    print!("{}", send(&layers, &store));
    let none: Option<Printer> = None;
    print!("{}", send(&none, &store));
    print!("{}", send(&Some(Printer { tag: 3 }), &store));
}
