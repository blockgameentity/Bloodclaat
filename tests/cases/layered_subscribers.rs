//! Layers over a subscriber that shares its state, as tracing-subscriber's `Layered`: each gets a `Context` that only
//! borrows the subscriber, so a copy of it copies a reference and counts nothing the subscriber holds.
use std::sync::Arc;

pub struct Registry {
    names: Arc<Vec<String>>,
}

pub struct Context<'a, S> {
    subscriber: Option<&'a S>,
    filter: u64,
}

impl<S> Clone for Context<'_, S> {
    fn clone(&self) -> Self {
        let subscriber = self.subscriber.as_ref().copied();
        Context { subscriber, filter: self.filter }
    }
}

pub trait Layer<S> {
    fn enabled(&self, level: u32, ctx: Context<'_, S>) -> bool;
    fn on_new_span(&self, name: &str, ctx: Context<'_, S>);
    fn on_record(&self, value: &str, ctx: Context<'_, S>);
}

pub struct Layered<A, B> {
    layer: A,
    inner: B,
}

impl<S, A: Layer<S>, B: Layer<S>> Layer<S> for Layered<A, B> {
    fn enabled(&self, level: u32, ctx: Context<'_, S>) -> bool {
        if self.layer.enabled(level, ctx.clone()) { self.inner.enabled(level, ctx) } else { false }
    }
    fn on_new_span(&self, name: &str, ctx: Context<'_, S>) {
        self.inner.on_new_span(name, ctx.clone());
        self.layer.on_new_span(name, ctx);
    }
    fn on_record(&self, value: &str, ctx: Context<'_, S>) {
        self.inner.on_record(value, ctx.clone());
        self.layer.on_record(value, ctx);
    }
}

pub struct Limit(u32);

impl Layer<Registry> for Limit {
    fn enabled(&self, level: u32, ctx: Context<'_, Registry>) -> bool {
        println!("limit {} asked for {level} by {}", self.0, ctx.filter);
        level <= self.0
    }
    fn on_new_span(&self, _name: &str, _ctx: Context<'_, Registry>) {}
    fn on_record(&self, _value: &str, _ctx: Context<'_, Registry>) {}
}

pub struct Printer {
    name: &'static str,
}

impl Layer<Registry> for Printer {
    fn enabled(&self, _level: u32, _ctx: Context<'_, Registry>) -> bool {
        true
    }
    fn on_new_span(&self, name: &str, ctx: Context<'_, Registry>) {
        let known = match ctx.subscriber {
            Some(s) => s.names.len(),
            None => 0,
        };
        println!("{}: span {name}, {known} known", self.name);
    }
    fn on_record(&self, value: &str, ctx: Context<'_, Registry>) {
        println!("{}: records {value} under {}", self.name, ctx.filter);
    }
}

fn run<L: Layer<Registry>>(layer: &L, registry: &Registry) {
    let ctx = Context { subscriber: Some(registry), filter: 7 };
    println!("{} {}", layer.enabled(2, ctx.clone()), layer.enabled(4, ctx.clone()));
    layer.on_new_span("request", ctx.clone());
    layer.on_record("ok", ctx);
}

fn main() {
    let names = Arc::new(vec!["a".to_string(), "b".to_string()]);
    let registry = Registry { names: names.clone() };
    let two = Layered { layer: Limit(3), inner: Printer { name: "inner" } };
    run(&Layered { layer: Printer { name: "outer" }, inner: Layered { layer: Limit(9), inner: two } }, &registry);
    println!("{names:?}");
}
