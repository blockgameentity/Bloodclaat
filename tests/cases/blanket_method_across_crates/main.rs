// A program that hands its own values to a dependency's builder, and has a shared type of its own.
use shared::{Builder, FromUnshared, IntoShared, SharedTimeSource, TimeSource, maybe_shared};
use std::sync::Arc;

struct Loud(u64);

impl TimeSource for Loud {
    fn now(&self) -> u64 {
        self.0
    }
}

impl Drop for Loud {
    fn drop(&mut self) {
        println!("{} goes", self.0);
    }
}

trait Greets {
    fn greet(&self) -> String;
}

struct Plain;

impl Greets for Plain {
    fn greet(&self) -> String {
        "plain".to_string()
    }
}

#[derive(Clone)]
struct SharedGreets(Arc<dyn Greets>);

impl SharedGreets {
    fn new(of: impl Greets + 'static) -> Self {
        SharedGreets(Arc::new(of))
    }
}

impl Greets for SharedGreets {
    fn greet(&self) -> String {
        format!("shared {}", self.0.greet())
    }
}

impl<T: Greets + 'static> FromUnshared<T> for SharedGreets {
    fn from_unshared(value: T) -> Self {
        maybe_shared(value, SharedGreets::new)
    }
}

fn greeting(of: impl Greets + 'static) -> String {
    let shared: SharedGreets = of.into_shared();
    shared.greet()
}

fn main() {
    let first = Builder::default().with(Some(Loud(3)));
    println!("{:?}", first.now());
    let shared: SharedTimeSource = Loud(4).into_shared();
    let second = Builder::default().with(Some(shared));
    println!("{:?}", second.now());
    println!("{}", greeting(Plain));
    println!("{}", greeting(SharedGreets::new(Plain)));
    let kept: Option<SharedGreets> = Some(Plain).map(IntoShared::into_shared);
    println!("{}", kept.is_some());
}
