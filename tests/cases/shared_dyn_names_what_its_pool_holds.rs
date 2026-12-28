// `Arc<dyn Connect>` of a client that names the type of the bodies in its pool, as hyper's `Client<C, B>` does:
// a body keeps a `Cell` in place, but the client holds none itself, only an `Arc` of the pool.
use std::cell::Cell;
use std::marker::PhantomData;
use std::sync::{Arc, Mutex};

struct Body {
    polls: Cell<u32>,
}

struct Pool<B> {
    idle: Option<Arc<Mutex<Vec<B>>>>,
}

struct Client<C, B> {
    connector: C,
    pool: Pool<B>,
    sends: PhantomData<B>,
}

trait Connect {
    fn call(&self, polls: u32) -> String;
}

struct Named(String);

impl Drop for Named {
    fn drop(&mut self) {
        println!("{} dropped", self.0);
    }
}

struct Adapter {
    client: Client<Named, Body>,
}

impl Connect for Adapter {
    fn call(&self, polls: u32) -> String {
        let Some(idle) = &self.client.pool.idle else { return "no pool".to_string() };
        let mut idle = idle.lock().unwrap();
        idle.push(Body { polls: Cell::new(polls) });
        format!("{} {}", self.client.connector.0, idle.len())
    }
}

#[derive(Clone)]
struct SharedConnector(Arc<dyn Connect>);

impl Connect for SharedConnector {
    fn call(&self, polls: u32) -> String {
        (*self.0).call(polls)
    }
}

fn main() {
    let bodies = Arc::new(Mutex::new(Vec::new()));
    let pool = Pool { idle: Some(bodies.clone()) };
    let one = SharedConnector(Arc::new(Adapter { client: Client { connector: Named("one".to_string()), pool, sends: PhantomData } }));
    let two = one.clone();
    println!("{}", one.call(1));
    println!("{}", two.call(2));
    drop(one);
    println!("{}", two.call(3));
    for b in bodies.lock().unwrap().iter() {
        b.polls.set(b.polls.get() * 10);
        println!("{}", b.polls.get());
    }
}
