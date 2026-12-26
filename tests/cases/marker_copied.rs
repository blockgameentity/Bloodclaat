//! A marker type over a message, `ByType<M>(PhantomData<M>)`, whose trait calls what of the message
//! needs effects: named by the methods of a type that is copied per message, and by itself.
use std::marker::PhantomData;
use std::sync::atomic::{AtomicU32, Ordering};

#[derive(Default)]
struct Cached {
    size: AtomicU32,
}

trait Message: Default {
    fn new() -> Self;
    fn merge(&mut self, from: &str);
    fn compute(&self) -> u32;
    fn cached(&self) -> u32;
    fn parse(from: &str) -> Self {
        let mut made = Self::new();
        made.merge(from);
        made
    }
}

#[derive(Default)]
struct Name {
    text: String,
    cached: Cached,
}

#[derive(Default)]
struct Count {
    n: u32,
    cached: Cached,
}

impl Message for Name {
    fn new() -> Self {
        Name::default()
    }
    fn merge(&mut self, from: &str) {
        self.text.push_str(from);
    }
    fn compute(&self) -> u32 {
        let size = self.text.len() as u32;
        self.cached.size.store(size, Ordering::Relaxed);
        size
    }
    fn cached(&self) -> u32 {
        self.cached.size.load(Ordering::Relaxed)
    }
}

impl Message for Count {
    fn new() -> Self {
        Count::default()
    }
    fn merge(&mut self, from: &str) {
        self.n += from.len() as u32 * 100;
    }
    fn compute(&self) -> u32 {
        self.cached.size.store(self.n, Ordering::Relaxed);
        self.n
    }
    fn cached(&self) -> u32 {
        self.cached.size.load(Ordering::Relaxed)
    }
}

trait TypeOf {
    type Value;
    const WIRE: u32;
    fn get(from: &str) -> Option<Self::Value>;
    fn compute(value: &Self::Value) -> u32;
    fn cached(value: &Self::Value) -> u32;
    fn with_length(value: &Self::Value) -> u32 {
        Self::compute(value) + Self::WIRE
    }
}

struct ByType<M: Message>(PhantomData<M>);

impl<M: Message + Default> TypeOf for ByType<M> {
    type Value = M;
    const WIRE: u32 = 2;
    fn get(from: &str) -> Option<M> {
        if from.is_empty() { None } else { Some(M::parse(from)) }
    }
    fn compute(value: &M) -> u32 {
        value.compute()
    }
    fn cached(value: &M) -> u32 {
        value.cached()
    }
}

trait Runtime {
    type Value;
    fn read(from: &str) -> Option<Self::Value>;
    fn sizes(value: &Self::Value) -> (u32, u32, u32);
}

struct ByRuntime<M>(PhantomData<M>);

impl<M: Message + Default> Runtime for ByRuntime<M> {
    type Value = M;
    fn read(from: &str) -> Option<M> {
        ByType::<M>::get(from)
    }
    fn sizes(value: &M) -> (u32, u32, u32) {
        let before = ByType::<M>::cached(value);
        (before, ByType::<M>::with_length(value), ByType::<M>::cached(value))
    }
}

fn shown<R: Runtime>(from: &str) -> Option<(u32, u32, u32)> {
    R::read(from).map(|v| R::sizes(&v))
}

fn main() {
    println!("{:?} {:?}", shown::<ByRuntime<Name>>("four"), shown::<ByRuntime<Name>>(""));
    println!("{:?}", shown::<ByRuntime<Count>>("four"));
    let direct = ByType::<Name>::get("a name").map(|n| (ByType::<Name>::with_length(&n), n.cached()));
    println!("{direct:?}");
}
